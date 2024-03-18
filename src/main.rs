mod knowledge_base;
mod api;

use std::{sync::Mutex, vec};

use actix_web::{
    middleware::Logger, web::{self, Data}, App, HttpServer    
};


use api::api::{get_kb, init_knowledge_base, not_found};
use crate::api::api::activate_chaining;

use knowledge_base::{BC::Bc,rule::Rule};

#[actix_web::main]
async fn main() -> std::io::Result<()> {

    std::env::set_var("RUST_LOG", "debug");
    std::env::set_var("RUST_BACKTRACE", "1");
    env_logger::init();


    let bc:Data<Mutex<Bc>> = Data::new(Mutex::new(Bc::with_base_regle(vec![
        Rule::new(["F".to_string()].to_vec(),["T".to_string()].to_vec()),
        Rule::new(vec!["H".to_string(),"T".to_string()].to_vec(),vec!["G".to_string()].to_vec())
    ])));

    HttpServer::new(move ||{

        let bc_data = Data::clone(&bc);
        App::new()
            .wrap(Logger::default())
            .app_data(bc_data)
            .service(init_knowledge_base)
            .service(activate_chaining)
            .service(get_kb)
            .default_service(web::route().to(not_found))
    })
    .bind(("127.0.0.1", 80))?
    .run()
    .await
}