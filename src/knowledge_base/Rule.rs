use serde::{Serialize,Deserialize};
use std::fmt;

#[derive(Debug,Clone,Serialize,Deserialize)]
pub struct Rule{
    premisses : Vec<String>,
    conclusions : Vec<String>,
}

/*
impl fmt::Display for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Rule : premisses: {}, conclusions: {} ",
                    self.premisses.join(" "), 
                    self.conclusions.join(" "))
    }
}*/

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