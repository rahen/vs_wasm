use crate::{VS, TextChunk}; // Bring in the namespace and structs from lib.rs
use wasm_bindgen::prelude::*;
use std::io::Cursor;

fn parse_office_format(file_type: &str) -> Option<office_oxide::DocumentFormat> {
    match file_type {
        "docx" => Some(office_oxide::DocumentFormat::Docx),
        "doc" => Some(office_oxide::DocumentFormat::Doc),
        "pptx" => Some(office_oxide::DocumentFormat::Pptx),
        "ppt" => Some(office_oxide::DocumentFormat::Ppt),
        _ => None,
    }
}

#[wasm_bindgen]
impl VS {
    pub fn parse(file_bytes: &[u8], file_type: &str, chunk_size: usize) -> Result<JsValue, JsValue> {
        let mut extracted_text = String::new();

        match file_type {
            "pdf" => {
                if let Ok(doc) = lopdf::Document::load_mem(file_bytes) {
                    let pages = doc.get_pages();
                    let mut page_nums: Vec<u32> = pages.keys().cloned().collect();
                    page_nums.sort_unstable();

                    for page_num in page_nums {
                        if let Ok(text) = doc.extract_text(&[page_num]) {
                            extracted_text.push_str(&text);
                            extracted_text.push(' ');
                        }
                    }
                }
            }
            "docx" | "doc" | "pptx" | "ppt" => {
                if let Some(format) = parse_office_format(file_type) {
                    if let Ok(doc) = office_oxide::Document::from_reader(Cursor::new(file_bytes.to_vec()), format) {
                        extracted_text = doc.plain_text();
                    }
                }
            }
            "txt" | "md" => {
                extracted_text = String::from_utf8_lossy(file_bytes).to_string();
            }
            _ => {
                return Err(JsValue::from_str(
                    "Unsupported file type. Provide one of: 'pdf', 'docx', 'doc', 'pptx', 'ppt', 'txt', 'md'.",
                ));
            }
        }

        if extracted_text.trim().is_empty() {
            return Err(JsValue::from_str("Failed to extract text. The file might be empty, an image scan, or corrupted."));
        }

        let mut chunks = Vec::new();
        let mut current_id = 1;
        let chars: Vec<char> = extracted_text.chars().collect();

        for chunk in chars.chunks(chunk_size) {
            let chunk_str: String = chunk.iter().collect();
            let finalized_text = chunk_str.trim().to_string();

            if !finalized_text.is_empty() {
                chunks.push(TextChunk {
                    chunk_id: current_id,
                    text: finalized_text,
                });
                current_id += 1;
            }
        }

        serde_wasm_bindgen::to_value(&chunks).map_err(|e| JsValue::from_str(&e.to_string()))
    }
}