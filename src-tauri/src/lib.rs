// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
/*
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}
*/
//chat app
//postgresql https://github.com/launchbadge/sqlx?tab=readme-ov-file#usage
//error checking? anyhow
//ui library? buefy
//tailwind
use tauri::{AppHandle, Emitter};
mod user;
#[tauri::command]
async fn user_creation(name:String,password:String){
  user::user_create(name,password).await.unwrap();
}
#[tauri::command]
async fn if_user_exists(name:String)->bool{
  return user::check_if_exists(name).await;
}
#[tauri::command]
async fn user_login(name:String,password:String)->bool{
  return user::check_user_login(name,password).await;
}
#[tauri::command]
async fn check(field:String,flag:String)->String{
  return user::check_creation_fields(field,flag).await;
}
#[tauri::command]
async fn create_new_account(username:String,password:String,email:String,birthday:String,country:String,name:String){
  user::new_user_create(username,password,email,birthday,country,name).await.unwrap();
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![user::check_creation_fields,user_creation,if_user_exists,user_login,create_new_account,user::if_verified,user::verify_data,user::check_email_validity])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

