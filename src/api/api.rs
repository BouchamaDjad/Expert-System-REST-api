use std::sync::Mutex;

use actix_web::{
    http::StatusCode,
    get,
    post,
    put, 
    web::{self, Data, Json, Path}, 
    HttpResponse, 
    Result
};

use log::{log, Level};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::knowledge_base::bc::Bc;
use crate::Rule;

#[derive(Deserialize)]
struct KbInitializer{
    base_fait: Vec<String>,
    base_regle: Vec<Rule>
}

#[derive(Deserialize,Serialize)]
struct Goals{
    goals: Vec<String>
}

#[derive(Serialize,Deserialize,Debug)]
enum ChainingType{
    Forward,
    Backward,
}

#[post("/init")]
async fn init_knowledge_base(bc_data:Data<Mutex<Bc>>,request:Json<KbInitializer>) -> HttpResponse {
    
    log!(Level::Debug,"request {}",serde_json::json!(request.base_fait).to_string());

    *(bc_data.lock().unwrap()) = Bc::new(
                            request.base_regle.clone(),
                            request.base_fait.clone()
                        );
    
    HttpResponse::Ok().json(json!(*(bc_data.lock().unwrap())))
}

#[put("/chaining/{chaining_type}")]
async fn activate_chaining(bc_data:Data<Mutex<Bc>>,chaining_type:Path<ChainingType>,request:Json<Goals>) -> HttpResponse {

    
    log!(Level::Debug,"request {} {}",serde_json::json!(*chaining_type).to_string(),serde_json::json!(request.goals.to_vec()));

    let mut bc = bc_data.lock().unwrap();

    let result:bool = match chaining_type.into_inner() {
        ChainingType::Forward => bc.forward_chaining(request.goals.clone()),
        ChainingType::Backward => bc.backward_chaining(request.goals.clone())
    };

   log!(Level::Debug,"result {}",result);

    match result {
        true => HttpResponse::Ok().json("Les goals ont été prouvé"),
        false => HttpResponse::new(StatusCode::INTERNAL_SERVER_ERROR)
    }
}

#[get("/")]
async fn get_kb(bc_data:Data<Mutex<Bc>>) -> HttpResponse{

    let bc = bc_data.lock().unwrap();
    
    log!(Level::Debug,"BC {:?}",bc);
    
    HttpResponse::Ok().json(json!(*bc))
}

async fn not_found() -> Result<HttpResponse> {

    let response = json!({
        "err_message": "endpoint not supported",
        "allowed endpoints":{
                "/KB/init": {
                    "method":"POST",
                    "body":["base_fait","base_regle"]
                },
                "/KB/chaining/{chaining_type}":{
                    "method":"PUT",
                    "body":["goals"],
                    "chaining-type":[
                        "Forward","Backward"
                    ]
                },
                "/KB/":{"method":"GET"}
        }
    });

    Ok(HttpResponse::NotFound().json(response))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/KB")
                    .service(init_knowledge_base)
                    .service(activate_chaining)
                    .service(get_kb)
                    .default_service(web::route().to(not_found))
    );
}