use std::sync::Mutex;

use actix_web::{
    middleware::Logger, 
    web::Data, 
    App, 
    HttpServer    
};

mod knowledge_base;
mod api;

use knowledge_base::{bc::Bc,rule::Rule};

#[actix_web::main]
async fn main() -> std::io::Result<()> {

    std::env::set_var("RUST_LOG", "debug");
    env_logger::init();

    let bc:Data<Mutex<Bc>> = Data::new(Mutex::new(Bc::default()));

    HttpServer::new(move ||{

        let bc_data = Data::clone(&bc);
        App::new()
            .wrap(Logger::default())
            .app_data(bc_data)
            .configure(api::api::config)
    })
    .bind(("127.0.0.1", 80))?
    .run()
    .await
}