use sqlx::postgres::PgPoolOptions;
use env_file_reader::read_file;
use sqlx::postgres::PgRow;
mod date;
use time::Date as TDate;
use time::UtcDateTime;
use std::any::Any;
//Main enum for validation of fields before submission to database
#[derive (Debug,Clone)]
enum Data{
    NotFilled(String),
    Filled,
}
//Enum used for verification of email and username fields
#[derive(Debug,Clone)]
pub enum Search{
    Found,
    NotFound,
}
//Enum used in sqlx queries for checking if the given value is in database
#[derive(sqlx::FromRow,serde::Serialize,Debug)]
pub struct User{
username:String,
password:String,
}
//Seperate struct for email query
#[derive(sqlx::FromRow,serde::Serialize,Debug)]
pub struct Email{
    email:String,
}
//Seperate struct for username query
#[derive(sqlx::FromRow,serde::Serialize,Debug,Clone)]
pub struct Username{
    username:String,
}
//Function is used for verification if a given email is already in the database, if its true than the values won't be sent to the database
pub async fn verify_email(email:String)->Search{
let server=read_file(".env").unwrap();
let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
let found=sqlx::query_as::<_,Email>("SELECT email FROM users WHERE email='' || $1 || ''").bind(email).fetch_all(&pool).await;
match found.unwrap(){
    value if value.len()==0 =>return Search::NotFound, 
    value if value.len() > 0=> return Search::Found, // why the value is greater than 0? because sqlx uses bitvec () to store values which are dynamic
    _=>return Search::NotFound,
}
}
//Function is used for verification if a given username is  already in the database, if its true than the values won't be sent to the database
pub async fn verify_username(username:String)->Search{
    let server=read_file(".env").unwrap();
    let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
    let found=sqlx::query_as::<_,Username>("SELECT username FROM users WHERE username='' || $1 || ''").bind(username).fetch_all(&pool).await;
    match found.unwrap(){
        value if value.len()==0 =>return Search::NotFound,
        value if value.len() > 0=> return Search::Found, // why the value is greater than 0? because sqlx uses bitvec () to store values which are dynamic
        _=>return Search::NotFound,
}
}
//Main function which verifies if the fields beforehand were filled for the submission
#[tauri::command]
pub async fn verify_data(password:String,birthday:String,country:String,name:String)->Result<(),String>{
//here we use Date struct from /user/date.rs to convert a string into TDate
let actual_birthday=date::Date::from(birthday);
//current day date, it will be changed in the next fix
let today=date::Date::from_utc(UtcDateTime::now());
//checks if password field was filled, thanks to correcting the variables on the frontend
let checked_password= |password:String|->Data{ if password.len() == 0 {return Data::NotFilled("Please fill the highlighted fields".to_string())} else {return Data::Filled}};
//checks if name field was filled, thanks to correcting the variables on the frontend
let checked_name=|name:String|->Data{if name.len() == 0{return Data::NotFilled("Please fill the highlighted fields".to_string())} else {return Data::Filled}};
//checks if country field was filled, thanks to correcting the variables on the frontend
let checked_country=|country:String|->Data{ if country.len() == 0 {return Data::NotFilled("Please fill the highlighted fields".to_string())} else {return Data::Filled}};
//checks if birthday field was filled, thanks to correcting the variables on the frontend
//function needs to be changed asap
let checked_birthday=|birthday:date::Date,actual_date:date::Date|->Data{if birthday == actual_date{return Data::NotFilled("Please fill the highlighted fields".to_string())} else {return Data::Filled}};
//thanks to enum destructurization we can display error on the frontend
match (checked_password(password),checked_name(name),checked_country(country),checked_birthday(actual_birthday,today)){
    (Data::NotFilled(message),_,_,_)=> return Err(message),
    (_,Data::NotFilled(message),_,_)=> return Err(message),
    (_,_,Data::NotFilled(message),_)=> return Err(message),
    (_,_,_,Data::NotFilled(message))=> return Err(message),
    (Data::Filled,Data::Filled,Data::Filled,Data::Filled)=> return Ok(()),
}
}
#[tauri::command]
//checks if email and username are registered or not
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
//creates a new user in the database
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
//checks on the login screen, if the username and password are registered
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
//checks the validity of the name field
#[tauri::command]
pub async fn check_name_validity(name:String)->String{
//through correcting variables on the frontend we can easily detect if someone didn't fill the field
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
