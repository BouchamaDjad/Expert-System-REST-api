use crate::knowledge_base::rule::Rule;

use serde::{Serialize,Deserialize};
use std::fmt;

#[derive(Debug,Serialize,Deserialize)]
pub struct Bc {
    base_regle: Vec<Rule>,
    base_fait: Vec<String>
}

/*
impl fmt::Display for Bc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "base fait:{}, base regle: {} ", 
                    self.base_fait.join("\t"), 
                    self.base_regle
                                .iter()
                                .map(|x:&Rule| x.to_string())
                                .collect::<Vec<String>>()
                                .concat())
    }
}*/

impl Bc {
    pub fn new(base_regle: Vec<Rule>, base_fait: Vec<String>) -> Self {
        Self { base_regle, base_fait }
    }

    pub fn with_base_regle(base_regle: Vec<Rule>) -> Self {
        Self { 
            base_regle: base_regle,
            base_fait: Vec::new() 
        }
    }
    
    pub fn forward_chaining(&mut self,faits:Vec<String>) -> bool{
        
        for fait in faits{
                let mut bra:Vec<Rule> = self.base_regle.clone();

                while bra.len() > 0  && !self.base_fait.contains(&fait){
                        let r = Bc::choisir(&mut bra);
                        self.base_fait.append(&mut r.conclusions().to_owned());
                }
                
                if !self.base_fait.contains(&fait){
                    return false;
                }
        }
        true
    }
    pub fn backward_chaining(&mut self,faits:Vec<String>) -> bool{
        
        let mut res = true;
        for fait in faits.iter() {
            res &= self.base_fait.contains(&fait);
        }

        if res {
            return true;
        }

        let mut p = faits.clone();
        while p.len() > 0 {
            
            let f = p.remove(0);

            if !self.base_fait.contains(&f){
            
                let mut s: Vec<Rule> = self.base_regle
                                            .iter()
                                            .filter(|&x| -> bool {
                                                (*x)
                                                                                                      .conclusions()
                                                                                                      .contains(&f)
                                            }
                                            )
                                            .map(|x| x.to_owned())
                                            .collect();
                
                if s.len() > 0 {
                    let a:Rule = Bc::choisir(&mut s);
                    
                    if self.backward_chaining(a.premisses().to_owned()){
                        for c in a.conclusions().iter() {   
                            self.base_fait.push(c.to_owned())
                        }
                    }

                    else {
                        return false;
                    }
                }
                else{
                    return false;
                }
                
            }
        }
        true
    }

    fn choisir(rules: &mut Vec<Rule>) -> Rule{
        rules.remove(0)
    }
    
    pub fn base_fait(&self) -> &[String] {
        &self.base_fait
    }
    
    pub fn set_base_fait(&mut self, base_fait: Vec<String>) {
        self.base_fait = base_fait;
    }
    
    pub fn base_regle(&self) -> &[Rule] {
        &self.base_regle
    }
    
    pub fn base_fait_mut(&mut self) -> &mut Vec<String> {
        &mut self.base_fait
    }
}