use sqlx::postgres::PgPoolOptions;
use env_file_reader::read_file;
use sqlx::postgres::PgRow;
mod date;
use time::Date as TDate;
use time::UtcDateTime;
use std::any::Any;
#[derive (Debug,Clone)]
enum Data{
    NotFilled(String),
    Filled,
}
#[derive(Debug,Clone)]
pub enum Search{
    Found,
    NotFound,
}
#[derive(sqlx::FromRow,serde::Serialize,Debug)]
pub struct User{
username:String,
password:String,
}
//create seperate structs for email and username, fix username
#[derive(sqlx::FromRow,serde::Serialize,Debug)]
pub struct Email{
    email:String,
}
#[derive(sqlx::FromRow,serde::Serialize,Debug,Clone)]
pub struct Username{
    username:String,
}

pub async fn verify_email(email:String)->Search{
let server=read_file(".env").unwrap();
let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
let found=sqlx::query_as::<_,Email>("SELECT email FROM users WHERE email='' || $1 || ''").bind(email).fetch_all(&pool).await;
match found.unwrap(){
    value if value.len()==0 =>return Search::NotFound,
    value if value.len() > 0=> return Search::Found,
    _=>return Search::NotFound,
}
}
pub async fn verify_username(username:String)->Search{
    let server=read_file(".env").unwrap();
    let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
    let found=sqlx::query_as::<_,Username>("SELECT username FROM users WHERE username='' || $1 || ''").bind(username).fetch_all(&pool).await;
    match found.unwrap(){
        value if value.len()==0 =>return Search::NotFound,
        value if value.len() > 0=> return Search::Found,
        _=>return Search::NotFound,
}
}
//birthday must be checked on typescript
//place emit to keep track of changes made to the birthday.
//expand it with username and email
//make errors red and made adequate emojis, also choose a 
#[tauri::command (rename_all = "snake_case")]
//port it as smaller functions which will work with vee-validate
pub async fn verify_data(password:String,birthday:String,country:String,name:String)->Result<(),String>{
let actual_birthday=date::Date::from(birthday);
let today=date::Date::from_utc(UtcDateTime::now());
let checked_password= |password:String|->Data{ if password.len() == 0 {return Data::NotFilled("Please fill the highlighted fields".to_string())} else {return Data::Filled}};
let checked_name=|name:String|->Data{if name.len() == 0{return Data::NotFilled("Please fill the highlighted fields".to_string())} else {return Data::Filled}};
let checked_country=|country:String|->Data{ if country.len() == 0 {return Data::NotFilled("Please fill the highlighted fields".to_string())} else {return Data::Filled}};
let checked_birthday=|birthday:date::Date,actual_date:date::Date|->Data{if birthday == actual_date{return Data::NotFilled("Please fill the highlighted fields".to_string())} else {return Data::Filled}};
match (checked_password(password),checked_name(name),checked_country(country),checked_birthday(actual_birthday,today)){
    (Data::NotFilled(message),_,_,_)=> return Err(message),
    (_,Data::NotFilled(message),_,_)=> return Err(message),
    (_,_,Data::NotFilled(message),_)=> return Err(message),
    (_,_,_,Data::NotFilled(message))=> return Err(message),
    (Data::Filled,Data::Filled,Data::Filled,Data::Filled)=> return Ok(()),
}
}
#[tauri::command ]
pub async fn if_verified(email:String,username:String)->Result<(),String>{
let verify_email=verify_email(email).await;
let verify_username=verify_username(username).await;
match (verify_email,verify_username){
    (Search::Found,Search::NotFound)=>return Err("Account with this email is already registered".to_string()),
    (Search::NotFound,Search::Found)=> return Err("Account with this username is already registered".to_string()),
    (Search::NotFound,Search::NotFound)=> return Ok(()),
    (Search::Found,Search::Found)=> return Err("Account with this email and username is already registered".to_string()),
}
}
pub async fn new_user_create(username:String,password:String,email:String,birthday:String,country:String,name:String)->Result<(),sqlx::Error>{
let server=read_file(".env")?;
let pool=PgPoolOptions::new().max_connections(2).connect(&server["POSTGRES_DB"]).await?;
let date=date::Date::from(birthday);
let (year,month,day)=date.return_as_tuple();
let sql_date=TDate::from_calendar_date(year,month,day).unwrap();
let _=sqlx::query("INSERT INTO users VALUES ('' || $1 || '','' || $2 || '','' || $3 || '',CAST('' || $4 || '' AS DATE ),'' || $5 || '','' || $6 || '')")
.bind(name).bind(password).bind(email).bind(sql_date).bind(country).bind(username).execute(&pool).await?;
Ok(())
}
#[tauri::command]
pub async fn check_user_login(username:String,password:String)->Result<(),String>{
let server=read_file(".env").unwrap();
let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
let found=sqlx::query_as::<_,User>("SELECT username,password FROM users WHERE username='' || $1 || '' AND password='' || $2 || ''").bind(username).bind(password).fetch_all(&pool).await;
match found.unwrap(){
    value if value.len()==0 =>return Err("User isn't registered yet, please register".to_string()),
    value if value.len() > 0=> return Ok(()),
    _=>return Ok(()),
}
}
#[tauri::command]
pub async fn check_name_validity(name:String)->String{
if name.len()== 0{
 return "Fill the field".to_string();
}
else{
    return "Field is valid".to_string()
}
}

#[tauri::command]
pub async fn check_email_validity(email:String)->String{
if email.len() == 0{
 return "Fill the field".to_string();
}
let server=read_file(".env").unwrap();
let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
let found=sqlx::query_as::<_,Email>("SELECT email FROM users WHERE email='' || $1 || '' ").bind(email).fetch_all(&pool).await;
match found.unwrap(){
value if value.len()==0 =>return "This email is not in use".to_string(),
value if value.len() > 0 => return "This email is already in use".to_string(),
_=>return "This email is not in use".to_string(),
}
}
#[tauri::command]
pub async fn check_user_validity(user:String)->String{
println!("{:?}",user);
if user.len() == 0{
    return "Fill the field".to_string();
}
let server=read_file(".env").unwrap();
let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
let found=sqlx::query_as::<_,Username>("SELECT username FROM users WHERE username='' || $1 || '' ").bind(user).fetch_all(&pool).await;

    match found.unwrap(){
    value if value.len()==0 =>return "This username is not in use".to_string(),
    value if value.len() > 0 => return "This username is already in use".to_string(),
    _=>return "This username is not in use".to_string(),
}
}
#[tauri::command]
pub fn check_password_validity(password:String)->String{
if password.len() == 0{
    return "Fill the field".to_string();
}
return "Field is valid".to_string();
}
