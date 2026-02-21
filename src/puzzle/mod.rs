pub mod content;
pub mod generator;
pub mod mutation;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompareMode {
    Exact,
    Semantic,
}

impl CompareMode {
    pub const ALL: [CompareMode; 2] = [CompareMode::Exact, CompareMode::Semantic];

    pub fn label(&self) -> &str {
        match self {
            CompareMode::Exact => "Exact",
            CompareMode::Semantic => "Semantic",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContentType {
    Code,
    Log,
    Metric,
}

impl ContentType {
    pub const ALL: [ContentType; 3] = [ContentType::Code, ContentType::Log, ContentType::Metric];

    pub fn label(&self) -> &str {
        match self {
            ContentType::Code => "Code",
            ContentType::Log => "Log",
            ContentType::Metric => "Metric",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    Python,
    Yaml,
    Go,
    Rust,
    Cpp,
}

impl Language {
    pub const ALL: [Language; 5] = [
        Language::Python,
        Language::Yaml,
        Language::Go,
        Language::Rust,
        Language::Cpp,
    ];

    pub fn label(&self) -> &str {
        match self {
            Language::Python => "Python",
            Language::Yaml => "YAML",
            Language::Go => "Go",
            Language::Rust => "Rust",
            Language::Cpp => "C++",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Puzzle {
    pub original: Vec<String>,
    pub modified: Vec<String>,
    pub differences: Vec<Difference>,
    pub mode: CompareMode,
    pub content_type: ContentType,
    pub language: Option<Language>,
}

#[derive(Debug, Clone)]
pub struct Difference {
    pub line: usize,
    pub kind: DiffKind,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiffKind {
    // Exact (공통)
    CharChange,
    LineSwap,
    LineMissing,
    LineAdded,
    ValueChange,
    OperatorChange,
    WhitespaceChange,
    // Semantic (공통)
    LogicChange,
    SemanticEquivalent,
    // Log
    SeverityChange,
    TimestampChange,
    ErrorCodeChange,
    StackTraceMissing,
    // Metric
    ValueAnomaly,
    OrderChange,
    StatusChange,
    MissingComponent,
    DistributionShift,
    GraphScaleChange,
}

impl DiffKind {
    pub fn is_real_difference(&self, mode: &CompareMode) -> bool {
        match mode {
            CompareMode::Exact => true,
            CompareMode::Semantic => !matches!(self, DiffKind::SemanticEquivalent),
        }
    }
}
