use tauri::{AppHandle, Emitter};
mod user;

//creates an account from the submit button in the app
#[tauri::command]
async fn create_new_account(username:String,password:String,email:String,birthday:String,country:String,name:String){
  user::new_user_create(username,password,email,birthday,country,name).await.unwrap();
}
//main loop of the program on the backend side
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        //main handler from which functions are passed to frontend (typescript)
        .invoke_handler(tauri::generate_handler![create_new_account,user::check_user_login,user::verify_data,user::check_email_validity,user::check_name_validity,user::check_user_validity,user::check_password_validity])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

