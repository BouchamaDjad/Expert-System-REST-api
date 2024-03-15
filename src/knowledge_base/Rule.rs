#[derive(Debug,Clone)]

pub struct Rule{
    premisses : Vec<String>,
    conclusions : Vec<String>,
}

impl Rule{
    pub fn new(premisses: Vec<String>, conclusions: Vec<String>) -> Self {
        Self { premisses, conclusions }
    }
    
    pub fn premisses(&self) -> &[String] {
        &self.premisses
    }
    
    pub fn conclusions(&self) -> &[String] {
        &self.conclusions
    }
}