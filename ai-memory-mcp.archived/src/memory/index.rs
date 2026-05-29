use crate::memory::model::{Memory, MemoryQueryResult};
use anyhow::Result;
use std::collections::HashMap;
use unicode_segmentation::UnicodeSegmentation;

/// Trait for memory search/indexing
#[async_trait::async_trait]
pub trait MemoryIndex: Send + Sync {
    /// Index a memory for search
    async fn index_memory(&self, memory: &Memory) -> Result<()>;

    /// Query similar memories
    async fn query(
        &self,
        query_text: &str,
        user_id: &str,
        project_id: &str,
        limit: Option<usize>,
    ) -> Result<Vec<MemoryQueryResult>>;

    /// Clear index (for deletion, rebuild, etc.)
    #[allow(dead_code)]
    async fn clear(&self) -> Result<()>;
}

/// Simple BM25-based in-memory index
/// This is a minimal implementation for v0
pub struct Bm25MemoryIndex {
    // In-memory index: (user_id, project_id) -> memory_id -> {term -> count}
    index: std::sync::Mutex<HashMap<(String, String), HashMap<String, HashMap<String, usize>>>>,
    // Store memories for retrieval
    memories: std::sync::Mutex<HashMap<String, Memory>>,
    // Document frequencies for BM25
    doc_freqs: std::sync::Mutex<HashMap<String, usize>>,
}

impl Bm25MemoryIndex {
    pub fn new() -> Self {
        Self {
            index: std::sync::Mutex::new(HashMap::new()),
            memories: std::sync::Mutex::new(HashMap::new()),
            doc_freqs: std::sync::Mutex::new(HashMap::new()),
        }
    }

    /// Tokenize text into terms (simple lowercase + split)
    fn tokenize(text: &str) -> Vec<String> {
        text.to_lowercase()
            .unicode_words()
            .map(|s| s.to_string())
            .collect()
    }

    /// Compute BM25 score
    /// Simplified: doesn't account for field length normalization yet
    fn bm25_score(
        query_terms: &[String],
        doc_terms: &[String],
        doc_freqs: &HashMap<String, usize>,
        total_docs: usize,
    ) -> f64 {
        if total_docs == 0 {
            return 0.0;
        }

        const K1: f64 = 1.5;
        const B: f64 = 0.75;
        let avg_doc_length = 100.0; // Approximate

        let doc_length = doc_terms.len() as f64;
        let mut score = 0.0;

        for query_term in query_terms {
            let doc_freq = doc_terms.iter().filter(|t| t == &query_term).count() as f64;
            let collection_freq = *doc_freqs.get(query_term).unwrap_or(&0) as f64;

            if collection_freq == 0.0 {
                continue;
            }

            let idf = ((total_docs as f64 - collection_freq + 0.5) / (collection_freq + 0.5) + 1.0)
                .ln();
            let numerator = doc_freq * (K1 + 1.0);
            let denominator =
                doc_freq + K1 * (1.0 - B + B * (doc_length / avg_doc_length));

            score += idf * (numerator / denominator);
        }

        score
    }
}

#[async_trait::async_trait]
impl MemoryIndex for Bm25MemoryIndex {
    async fn index_memory(&self, memory: &Memory) -> Result<()> {
        let tokens = Self::tokenize(&memory.text);

        let mut index = self.index.lock().unwrap();
        let mut memories = self.memories.lock().unwrap();
        let mut doc_freqs = self.doc_freqs.lock().unwrap();

        let key = (memory.user_id.clone(), memory.project_id.clone());

        // Update index
        let terms_map = index.entry(key).or_insert_with(HashMap::new);
        let token_counts = terms_map.entry(memory.id.clone()).or_insert_with(HashMap::new);

        for token in &tokens {
            *token_counts.entry(token.clone()).or_insert(0) += 1;
            *doc_freqs.entry(token.clone()).or_insert(0) += 1;
        }

        // Store memory
        memories.insert(memory.id.clone(), memory.clone());

        Ok(())
    }

    async fn query(
        &self,
        query_text: &str,
        user_id: &str,
        project_id: &str,
        limit: Option<usize>,
    ) -> Result<Vec<MemoryQueryResult>> {
        let query_terms = Self::tokenize(query_text);
        let index = self.index.lock().unwrap();
        let memories = self.memories.lock().unwrap();
        let doc_freqs = self.doc_freqs.lock().unwrap();

        let key = (user_id.to_string(), project_id.to_string());
        let terms_map = match index.get(&key) {
            Some(m) => m,
            None => return Ok(Vec::new()),
        };

        let total_docs = terms_map.len();

        let mut results = Vec::new();

        for (doc_id, token_counts) in terms_map {
            let memory = match memories.get(doc_id) {
                Some(m) => m,
                None => continue,
            };

            let doc_tokens: Vec<String> = token_counts
                .iter()
                .flat_map(|(term, count)| vec![term.clone(); *count])
                .collect();

            let score =
                Self::bm25_score(&query_terms, &doc_tokens, &doc_freqs, total_docs);

            if score > 0.0 {
                results.push((memory.clone(), score));
            }
        }

        // Sort by score (descending), then by importance
        results.sort_by(|a, b| {
            let score_cmp = b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal);
            if score_cmp != std::cmp::Ordering::Equal {
                score_cmp
            } else {
                b.0.importance.cmp(&a.0.importance)
            }
        });

        let limit = limit.unwrap_or(10);
        let results = results
            .into_iter()
            .take(limit)
            .map(|(memory, score)| MemoryQueryResult { memory, score: score / 100.0 })
            .collect();

        Ok(results)
    }

    async fn clear(&self) -> Result<()> {
        self.index.lock().unwrap().clear();
        self.memories.lock().unwrap().clear();
        self.doc_freqs.lock().unwrap().clear();
        Ok(())
    }
}

impl Default for Bm25MemoryIndex {
    fn default() -> Self {
        Self::new()
    }
}
