use wasm_bindgen::prelude::*;
use serde::{Serialize, Deserialize};

// Register your submodules so Rust knows they exist
pub mod parser;
pub mod embeddings;

// Shared structures that the parser needs to construct and search needs to read
#[derive(Serialize, Deserialize, Clone)]
pub struct TextChunk {
    pub chunk_id: usize,
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct VectorNode {
    pub id: usize,
    pub text: String,
    pub embedding: Vec<f32>,
}

#[derive(Serialize, Deserialize)]
pub struct SearchResult {
    pub id: usize,
    pub text: String,
    pub score: f32,
}

// Declare the root namespace struct ONCE here
#[wasm_bindgen]
pub struct VS;

#[wasm_bindgen]
impl VS {
    // Core Mathematical Block: Cosine Similarity
    pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
        if a.len() != b.len() || a.is_empty() {
            return 0.0;
        }
        let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

        if norm_a == 0.0 || norm_b == 0.0 {
            return 0.0;
        }
        dot_product / (norm_a * norm_b)
    }

    // Core Runtime Block: Database Scanner
    pub fn search(query_vector_js: JsValue, database_js: JsValue, top_k: usize) -> Result<JsValue, JsValue> {
        let query_vector: Vec<f32> = serde_wasm_bindgen::from_value(query_vector_js)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        let database: Vec<VectorNode> = serde_wasm_bindgen::from_value(database_js)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        let mut score_matrix: Vec<SearchResult> = database
            .into_iter()
            .map(|node| {
                let score = VS::cosine(&query_vector, &node.embedding);
                SearchResult {
                    id: node.id,
                    text: node.text,
                    score,
                }
            })
            .collect();

        score_matrix.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
        score_matrix.truncate(top_k);

        serde_wasm_bindgen::to_value(&score_matrix).map_err(|e| JsValue::from_str(&e.to_string()))
    }
}