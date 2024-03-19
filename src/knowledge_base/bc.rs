use crate::knowledge_base::rule::Rule;

use serde::{Serialize,Deserialize};

#[derive(Debug,Serialize,Deserialize)]
pub struct Bc {
    base_regle: Vec<Rule>,
    base_fait: Vec<String>
}

impl Bc {
    pub fn new(base_regle: Vec<Rule>, base_fait: Vec<String>) -> Self {
        Self { base_regle, base_fait }
    }

    pub fn default() -> Self {
        Self { 
            base_regle: Vec::new(),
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
    
}