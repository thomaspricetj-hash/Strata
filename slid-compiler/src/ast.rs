use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Param {
    pub name: String,
    pub typ: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Function {
    pub name: String,
    pub params: Vec<Param>,
    pub ret: String,
    pub body: String,
    pub pub_: bool,
    pub hot: bool,
    pub window_size: Option<usize>,
    pub window_slide: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Module {
    pub kind: String, // master or delta
    pub name: String,
    pub functions: Vec<Function>,
}
