use std::sync::Mutex;

use actix_web::{
    get, put, http::StatusCode, post, web::{Data, Json,Path}, HttpResponse, Result
};

use log::{log, Level};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::knowledge_base::BC::Bc;

#[derive(Deserialize)]
pub struct KbInitializer{
    pub base_fait: Vec<String>
}

#[derive(Deserialize)]
pub struct Goals{
    pub goals: Vec<String>
}


#[derive(Serialize,Deserialize,Debug)]
enum ChainingType{
    Forward,
    Backward,
}

#[post("/KB/init/")]
pub async fn init_knowledge_base(bc_data:Data<Mutex<Bc>>,request:Json<KbInitializer>) -> HttpResponse {
    
    log!(Level::Debug,"request {}",serde_json::json!(request.base_fait).to_string());

    let mut bc = bc_data.lock().unwrap();
    
    bc.set_base_fait(request.into_inner().base_fait.clone());
    
    HttpResponse::Ok().json(json!(*bc))
}

#[put("/KB/chaining/{chaining_type}/")]
pub async fn activate_chaining(bc_data:Data<Mutex<Bc>>,
                    chaining_type:Path<ChainingType>,
                    request:Json<Goals>) -> HttpResponse {

    
    log!(Level::Debug,"request {} {}",serde_json::json!(*chaining_type).to_string(),serde_json::json!(request.goals.to_vec()));

    let mut bc = bc_data.lock().unwrap();

    let result:bool = match chaining_type.into_inner() {
        ChainingType::Forward => bc.forward_chaining(request.goals.clone()),
        ChainingType::Backward => bc.backward_chaining(request.goals.clone())
    };

   log!(Level::Debug,"result {}",result);

    match result {
        true => HttpResponse::Ok().json(format!("Le fait {:?} a été prouvé\n",request.goals.to_vec())),
        false => HttpResponse::new(StatusCode::INTERNAL_SERVER_ERROR)
    }
}

#[get("/KB/")]
pub async fn get_kb(bc_data:Data<Mutex<Bc>>) -> HttpResponse{

    let bc = bc_data.lock().unwrap();
    
    log!(Level::Debug,"BC {:?}",bc);
    
    HttpResponse::Ok().json(json!(*bc))
}

pub async fn not_found() -> Result<HttpResponse> {

    let response = json!({
        "err_message": "endpoint not supported".to_string(),
        "allowed endpoints":[
                "/KB/init/",
                "/KB/chaining/{chaining_type}/",
                "/KB/"
        ]
    });

    Ok(HttpResponse::NotFound().json(response))
}