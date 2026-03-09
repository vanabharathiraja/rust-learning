//! # nlp-lab
//!
//! Lightweight NLP primitives that compile to WASM:
//!
//! | Module         | What it does                                    |
//! |----------------|-------------------------------------------------|
//! | `tokenizer`    | Whitespace + punctuation tokenizer              |
//! | `spell`        | zspell dictionary wrapper (en / ar)              |
//! | `tfidf`        | TF-IDF scorer over a small in-memory corpus     |
//! | `embeddings`   | Toy bag-of-words vector + cosine similarity     |
//! | `pipeline`     | Composable `|>` style NLP pipeline              |
//!
//! Build: `wasm-pack build crates/nlp-lab --target web`

use wasm_bindgen::prelude::*;
use std::collections::HashMap;

#[wasm_bindgen(start)]
pub fn init() {
    console_error_panic_hook::set_once();
    wasm_logger::init(wasm_logger::Config::default());
    log::info!("nlp-lab initialised");
}

// ═══════════════════════════════════════════════════════════════
//  1. Tokenizer
// ═══════════════════════════════════════════════════════════════

/// Tokenize text into lowercase alphabetic/numeric tokens.
///
/// ```
/// let tokens = tokenize("Hello, World! Rust 2024.");
/// assert_eq!(tokens, vec!["hello", "world", "rust", "2024"]);
/// ```
#[wasm_bindgen]
pub fn tokenize(text: &str) -> Vec<JsValue> {
    tokenize_rs(text)
        .into_iter()
        .map(|s| JsValue::from_str(&s))
        .collect()
}

pub fn tokenize_rs(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut buf = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            buf.extend(ch.to_lowercase());
        } else if !buf.is_empty() {
            tokens.push(buf.clone());
            buf.clear();
        }
    }
    if !buf.is_empty() { tokens.push(buf); }
    tokens
}

/// Remove common English stop-words from a token list.
#[wasm_bindgen]
pub fn remove_stopwords(tokens: Vec<JsValue>) -> Vec<JsValue> {
    const STOPS: &[&str] = &[
        "a","an","the","and","or","but","is","are","was","were",
        "in","on","at","to","for","of","with","that","this","it",
        "as","by","be","do","if","so","not","no","we","you","i",
    ];
    tokens
        .into_iter()
        .filter(|v| {
            let s = v.as_string().unwrap_or_default();
            !STOPS.contains(&s.as_str())
        })
        .collect()
}

// ═══════════════════════════════════════════════════════════════
//  2. Spell Checker (zspell)
// ═══════════════════════════════════════════════════════════════
//
//  zspell dictionaries are loaded as static strings.
//  In a real project you'd embed them with `include_str!`:
//
//    .config_str(include_str!("../../dicts/en_US.aff"))
//    .wordlist_str(include_str!("../../dicts/en_US.dic"))
//
//  We ship a tiny inline dictionary for demonstration so the crate
//  compiles without extra asset files in the repo.

/// A spell-checker backed by zspell.
#[wasm_bindgen]
pub struct SpellChecker {
    dict: zspell::Dictionary,
}

// Minimal inline Hunspell .aff (no affixes) and .dic
const MINI_AFF: &str = "SET UTF-8\n";
const MINI_DIC: &str = "\
20
hello
world
rust
wasm
rendering
engine
tokenize
pipeline
spell
check
light
weight
model
language
inference
embedding
vector
cosine
similarity
distance
";

#[wasm_bindgen]
impl SpellChecker {
    /// Build checker from the bundled mini-dictionary.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<SpellChecker, JsValue> {
        let dict = zspell::Dictionary::builder()
            .config_str(MINI_AFF)
            .wordlist_str(MINI_DIC)
            .build()
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(SpellChecker { dict })
    }

    /// Returns `true` if the word is in the dictionary.
    pub fn check(&self, word: &str) -> bool {
        self.dict.check_word(word)
    }

    /// Spell-check a sentence; returns JSON list of unknown words.
    pub fn check_sentence(&self, text: &str) -> String {
        let unknown: Vec<String> = tokenize_rs(text)
            .into_iter()
            .filter(|w| !self.dict.check_word(w))
            .collect();
        format!("[{}]", unknown.iter().map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(","))
    }
}

// ═══════════════════════════════════════════════════════════════
//  3. TF-IDF
// ═══════════════════════════════════════════════════════════════

/// In-memory TF-IDF index.
#[wasm_bindgen]
pub struct TfIdf {
    // doc_id → token → tf
    docs: Vec<HashMap<String, f64>>,
}

#[wasm_bindgen]
impl TfIdf {
    #[wasm_bindgen(constructor)]
    pub fn new() -> TfIdf {
        TfIdf { docs: Vec::new() }
    }

    /// Add a document to the corpus.
    pub fn add_document(&mut self, text: &str) {
        let tokens = tokenize_rs(text);
        let n = tokens.len() as f64;
        let mut freq: HashMap<String, f64> = HashMap::new();
        for t in tokens { *freq.entry(t).or_insert(0.0) += 1.0 / n; }
        self.docs.push(freq);
    }

    /// Score `query` against all documents; returns JSON array of scores.
    pub fn score(&self, query: &str) -> String {
        let q_tokens = tokenize_rs(query);
        let n_docs = self.docs.len() as f64;

        let scores: Vec<f64> = self.docs.iter().map(|doc| {
            q_tokens.iter().map(|t| {
                let tf = *doc.get(t).unwrap_or(&0.0);
                let df = self.docs.iter().filter(|d| d.contains_key(t)).count() as f64;
                let idf = if df > 0.0 { (n_docs / df).ln() + 1.0 } else { 0.0 };
                tf * idf
            }).sum::<f64>()
        }).collect();

        format!("[{}]", scores.iter().map(|s| format!("{s:.4}")).collect::<Vec<_>>().join(","))
    }
}

// ═══════════════════════════════════════════════════════════════
//  4. Bag-of-Words embedding & cosine similarity
// ═══════════════════════════════════════════════════════════════

/// Bag-of-words vector over a fixed vocabulary.
#[wasm_bindgen]
pub struct BowEmbedder {
    vocab: Vec<String>,
}

#[wasm_bindgen]
impl BowEmbedder {
    /// Build from a whitespace-separated vocabulary string.
    #[wasm_bindgen(constructor)]
    pub fn new(vocab_str: &str) -> BowEmbedder {
        let vocab = vocab_str
            .split_whitespace()
            .map(|s| s.to_lowercase())
            .collect();
        BowEmbedder { vocab }
    }

    /// Encode text → JSON float array (vocab-length vector).
    pub fn encode(&self, text: &str) -> String {
        let tokens = tokenize_rs(text);
        let counts: HashMap<String, f64> = tokens.iter().fold(HashMap::new(), |mut m, t| {
            *m.entry(t.clone()).or_insert(0.0) += 1.0;
            m
        });
        let vec: Vec<f64> = self.vocab.iter().map(|w| *counts.get(w).unwrap_or(&0.0)).collect();
        format!("[{}]", vec.iter().map(|v| format!("{v:.1}")).collect::<Vec<_>>().join(","))
    }

    /// Cosine similarity between two texts (0 = orthogonal, 1 = identical).
    pub fn cosine(&self, a: &str, b: &str) -> f64 {
        let va = self.encode_vec(a);
        let vb = self.encode_vec(b);
        cosine_similarity(&va, &vb)
    }

    fn encode_vec(&self, text: &str) -> Vec<f64> {
        let tokens = tokenize_rs(text);
        let counts: HashMap<String, f64> = tokens.iter().fold(HashMap::new(), |mut m, t| {
            *m.entry(t.clone()).or_insert(0.0) += 1.0;
            m
        });
        self.vocab.iter().map(|w| *counts.get(w).unwrap_or(&0.0)).collect()
    }
}

fn cosine_similarity(a: &[f64], b: &[f64]) -> f64 {
    let dot: f64      = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let mag_a: f64    = a.iter().map(|x| x * x).sum::<f64>().sqrt();
    let mag_b: f64    = b.iter().map(|x| x * x).sum::<f64>().sqrt();
    if mag_a == 0.0 || mag_b == 0.0 { 0.0 } else { dot / (mag_a * mag_b) }
}

// ═══════════════════════════════════════════════════════════════
//  5. NLP Pipeline
// ═══════════════════════════════════════════════════════════════

/// A composable NLP pipeline.  Add steps; call `run(text)`.
///
/// JS usage:
/// ```js
/// const p = new NlpPipeline();
/// p.add_step("tokenize");
/// p.add_step("lowercase");
/// p.add_step("stopwords");
/// const result = p.run("The quick brown Fox jumps!");
/// ```
#[wasm_bindgen]
pub struct NlpPipeline {
    steps: Vec<String>,
}

#[wasm_bindgen]
impl NlpPipeline {
    #[wasm_bindgen(constructor)]
    pub fn new() -> NlpPipeline {
        NlpPipeline { steps: Vec::new() }
    }

    /// Add a named step: `"tokenize"`, `"lowercase"`, `"stopwords"`.
    pub fn add_step(&mut self, step: &str) {
        self.steps.push(step.to_string());
    }

    /// Run the pipeline; returns JSON array of resulting tokens.
    pub fn run(&self, text: &str) -> String {
        let mut tokens: Vec<String> = vec![text.to_string()];

        for step in &self.steps {
            tokens = match step.as_str() {
                "tokenize"  => tokenize_rs(&tokens.join(" ")),
                "lowercase" => tokens.into_iter().map(|t| t.to_lowercase()).collect(),
                "stopwords" => {
                    const STOPS: &[&str] = &[
                        "a","an","the","and","or","is","are","was","in","on","to","of","it","be",
                    ];
                    tokens.into_iter().filter(|t| !STOPS.contains(&t.as_str())).collect()
                }
                other => {
                    log::warn!("unknown pipeline step: {other}");
                    tokens
                }
            };
        }
        format!("[{}]", tokens.iter().map(|t| format!("\"{t}\"")).collect::<Vec<_>>().join(","))
    }
}
