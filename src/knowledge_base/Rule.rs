use serde::{Serialize,Deserialize};

#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct Rule{
    premisses : Vec<String>,
    conclusions : Vec<String>,
}

impl Rule{
    
    pub fn premisses(&self) -> &[String] {
        &self.premisses
    }
    
    pub fn conclusions(&self) -> &[String] {
        &self.conclusions
    }
}