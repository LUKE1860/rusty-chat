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
    //we read from the .env file through env-file-reader
    let server=read_file(".env").unwrap();
    //then we create a pool with uri of the server
    let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
    //we search for  given username in the database.
    let found=sqlx::query_as::<_,Username>("SELECT username FROM users WHERE username='' || $1 || ''").bind(username).fetch_all(&pool).await;
    //then we match a bitvec<Username> from the query_as to check by length if the username was found.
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
//we use a function which checks if the account with given email exists and returns an Search enum
let verify_email=verify_email(email).await;
//we use a function which checks if the account with given username exists and returns a Search enum
let verify_username=verify_username(username).await;
//thanks to destructurization of enums we can match the two values and indentify the results
//Ok and Err are needed to error handle the function on the frontend
match (verify_email,verify_username){
    (Search::Found,Search::NotFound)=>return Err("Account with this email is already registered".to_string()),
    (Search::NotFound,Search::Found)=> return Err("Account with this username is already registered".to_string()),
    (Search::NotFound,Search::NotFound)=> return Ok(()),
    (Search::Found,Search::Found)=> return Err("Account with this email and username is already registered".to_string()),
}
}
//creates a new user in the database
pub async fn new_user_create(username:String,password:String,email:String,birthday:String,country:String,name:String)->Result<(),sqlx::Error>{
//reads a .env file from env-file-reader
let server=read_file(".env")?;
//then we create a pool from database uri 
let pool=PgPoolOptions::new().max_connections(2).connect(&server["POSTGRES_DB"]).await?;
//creates date from Date struct 
let date=date::Date::from(birthday);
//we return the fields of Date struct as tuples
let (year,month,day)=date.return_as_tuple();
//we create date compatible with SQL
let sql_date=TDate::from_calendar_date(year,month,day).unwrap();
//we do a query to insert data into database, we need to cast the fourth variable to date for it to work
let _=sqlx::query("INSERT INTO users VALUES ('' || $1 || '','' || $2 || '','' || $3 || '',CAST('' || $4 || '' AS DATE ),'' || $5 || '','' || $6 || '')")
.bind(name).bind(password).bind(email).bind(sql_date).bind(country).bind(username).execute(&pool).await?;
Ok(())
}
//checks on the login screen, if the username and password are registered
#[tauri::command]
pub async fn check_user_login(username:String,password:String)->Result<(),String>{
//we read from the .env file through env-file-reader
let server=read_file(".env").unwrap();
//then we create a pool with uri of the server
let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
//we search for given username and password in the database
let found=sqlx::query_as::<_,User>("SELECT username,password FROM users WHERE username='' || $1 || '' AND password='' || $2 || ''").bind(username).bind(password).fetch_all(&pool).await;
//then we match bitvec<User> and check the length of it to verify if they are registered or not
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
return "Field is valid".to_string()
}
//checks the validity of the email field
//We have three messages tied to this field
#[tauri::command]
pub async fn check_email_validity(email:String)->String{
//through correcting variables on the frontend we can easily detect if someone didn't fill the field
if email.len() == 0{
 return "Fill the field".to_string();
}
//we read .env file from env-file-reader
let server=read_file(".env").unwrap();
//we establish a pool from the uri of the database
let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
//we search for email in the database
let found=sqlx::query_as::<_,Email>("SELECT email FROM users WHERE email='' || $1 || '' ").bind(email).fetch_all(&pool).await;
//we match bitvec<Email> to check if email is already in use
match found.unwrap(){
value if value.len()==0 =>return "This email is not in use".to_string(),
value if value.len() > 0 => return "This email is already in use".to_string(),
_=>return "This email is not in use".to_string(),
}
}
#[tauri::command]
pub async fn check_user_validity(user:String)->String{
//thanks to corrected strings on the frontend we can easily detect empty fields
if user.len() == 0{
    return "Fill the field".to_string();
}
//we read .env file from env-file-reader
let server=read_file(".env").unwrap();
//then we create a pool from the uri of the database
let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
//we search for username in the database
let found=sqlx::query_as::<_,Username>("SELECT username FROM users WHERE username='' || $1 || '' ").bind(user).fetch_all(&pool).await;
// we match bitvec<Username> and check if the username is already in use
    match found.unwrap(){
    value if value.len()==0 =>return "This username is not in use".to_string(),
    value if value.len() > 0 => return "This username is already in use".to_string(),
    _=>return "This username is not in use".to_string(),
}
}
//checks the validity of the password
#[tauri::command]
pub fn check_password_validity(password:String)->String{
//thanks to correcting strings in the frontend we can easily detect empty fields
if password.len() == 0{
    return "Fill the field".to_string();
}
return "Field is valid".to_string();
}
