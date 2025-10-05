use sqlx::postgres::PgPoolOptions;
use env_file_reader::read_file;
use sqlx::postgres::PgRow;
mod date;
use time::Date as TDate;
use time::UtcDateTime;
use std::any::Any;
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
#[derive(sqlx::FromRow,serde::Serialize,Debug)]
pub struct Username{
    username:String,
}
impl User{
    fn from(username:String,password:String)->Self{
        User{username:username,password:password}
    }
}
pub async fn verify_email(email:String)->Search{
let server=read_file(".env").unwrap();
let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
let found=sqlx::query_as::<_,Email>("SELECT email FROM users WHERE email='' || $1 || ''").bind(email).fetch_all(&pool).await;
match found.unwrap(){
    value if value.len()==0 =>return Search::NotFound,
    value if value.len()==3=> return Search::Found,
    _=>return Search::NotFound,
}
}
pub async fn verify_username(username:String)->Search{
    let server=read_file(".env").unwrap();
    let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
    let found=sqlx::query_as::<_,Username>("SELECT username FROM users WHERE username='' || $1 || ''").bind(username).fetch_all(&pool).await;
    match found.unwrap(){
        value if value.len()==0 =>return Search::NotFound,
        value if value.len()==3=> return Search::Found,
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
let checked_password= |password:String|->Data{ if password.len() == 0 {return Data::NotFilled("You haven't fill the password field".to_string())} else {return Data::Filled}};
let checked_name=|name:String|->Data{if name.len() == 0{return Data::NotFilled("You haven't fill the name field".to_string())} else {return Data::Filled}};
let checked_country=|country:String|->Data{ if country.len() == 0 {return Data::NotFilled("You haven't fill the country field".to_string())} else {return Data::Filled}};
let checked_birthday=|birthday:date::Date,actual_date:date::Date|->Data{if birthday != actual_date{return Data::NotFilled("You haven't fill the birthday field".to_string())} else {return Data::Filled}};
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
    (Search::Found,_)=>return Err("Account with this email is already registered".to_string()),
    (_,Search::Found)=> return Err("Account with this username is already registered".to_string()),
    (Search::NotFound,Search::NotFound)=> return Ok(()),
}
}
pub async fn check_if_exists(username:String)->bool{
let server=read_file(".env").unwrap();
let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
let found=sqlx::query_as::<_,Username>("SELECT username FROM users WHERE username='' || $1 || ''").bind(username).fetch_all(&pool).await;
match found.unwrap(){
    value if value.len()==0 =>return false,
    value if value.len()==3=> return true,
    _=>return false,
}
}
pub async fn user_create(username:String,password:String)->Result<(),sqlx::Error>{
let server=read_file(".env")?;
let pool=PgPoolOptions::new().max_connections(2)
.connect(&server["POSTGRES_DB"]).await?;
let _=sqlx::query("INSERT INTO users VALUES ('' || $1 || '','' || $2 || '')").bind(username).bind(password).execute(&pool).await?;
    Ok(())
}
pub async fn new_user_create(username:String,password:String,email:String,birthday:String,country:String,name:String)->Result<(),sqlx::Error>{
let server=read_file(".env")?;
let pool=PgPoolOptions::new().max_connections(2).connect(&server["POSTGRES_DB"]).await?;
let date=date::Date::from(birthday);
let (year,month,day)=date.return_as_tuple();
let sql_date=TDate::from_calendar_date(year,month,day).unwrap();
let _=sqlx::query("INSERT INTO users VALUES ('' || $1 || '','' || $2 || '','' || $3 || '',CAST('' || $4 || '' AS DATE ),'' || $5 || '')")
.bind(username).bind(password).bind(email).bind(sql_date).bind(country).execute(&pool).await?;
Ok(())
}
#[tauri::command]
pub async fn check_user_login(username:String,password:String)->bool{
let server=read_file(".env").unwrap();
let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
let found=sqlx::query_as::<_,User>("SELECT username,password FROM users WHERE username='' || $1 || '' AND password='' || $2 || ''").bind(username).bind(password).fetch_all(&pool).await;
match found.unwrap(){
    value if value.len()==0 =>return false,
    value if value.len()==3=> return true,
    _=>return false,
}
}
#[tauri::command]
pub async fn check_creation_fields(field:String,flag:String)->String{
    let vec:Vec<&str>=flag.split(" ").collect();
    for i in vec{
        println!("*{i}*")
    }
    match flag.clone(){
    val if val == "name".to_string()=>{
        println!("1.i was here");
     let checked_field=|name:String|->String{if name.len() == 0 {"Fill the name field".to_string()} else{"true".to_string()}};
     checked_field(field)
    },
    val if val == "date".to_string()=>{
        println!("2.i was here");
    if field.len() == 0 {
        return "Fill the date field".to_string();
    }
    else if field.len() != 0 {
        println!("3.i was here");
    let actual_birthday=date::Date::from(field);
    let today=date::Date::from_utc(UtcDateTime::now());
    let checked_field=|birthday:date::Date,actual_date:date::Date|->String{if birthday != actual_date{"Fill the date field".to_string()} else {"true".to_string()}};
    return checked_field(actual_birthday,today);
    }
    return "true".to_string();
    },
    val if val == "country".to_string()=>{
        println!("4.i was here");
    let checked_field=|country:String|->String{if country.len() == 0{"Fill the country field".to_string()}else{"true".to_string()}};
    checked_field(field)
    },
    val if val=="username".to_string()=>{
        println!("5.i was here");
    if field.len() != 0{
        let server=read_file(".env").unwrap();
        let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
        let found=sqlx::query_as::<_,Username>("SELECT username FROM users WHERE username='' || $1 || '' ").bind(field).fetch_all(&pool).await;
    match found.unwrap(){
    value if value.len()==0 =>return "true".to_string(),
    value if value.len()==3 => return "This username is already in use".to_string(),
    _=>return "true".to_string(),
}
    }
    else{
        return "Fill the username field".to_string()
    }
    },
    val if val=="email".to_string()=>{
        println!("6.i was here");
    if field.len() != 0{
        let server=read_file(".env").unwrap();
        let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
        let found=sqlx::query_as::<_,Email>("SELECT email FROM users WHERE email='' || $1 || '' ").bind(field).fetch_all(&pool).await;
    match found.unwrap(){
    value if value.len()==0 =>return "true".to_string(),
    value if value.len()==3 => return "This email is already in use".to_string(),
    _=>return "true".to_string(),
    }
    }
    else{
        return "Fill the email field".to_string();
    }
    },
    val if val=="password".to_string()=>{
        println!("7.i was here");
        let checked_field=|password:String|->String{if password.len() == 0 {"Fill the password field".to_string()} else{"true".to_string()}};
        checked_field(field)
    },
    _=>return "true".to_string(),
}

}
#[tauri::command]
async fn check_email_validity(email:String)->String{
if name.len() == 0{
 return "Fill the fields".to_string()
}
else{
    let server=read_file(".env").unwrap();
    let pool=PgPoolOptions::new().max_connections(1).connect(&server["POSTGRES_DB"]).await.unwrap();
    let found=sqlx::query_as::<_,Email>("SELECT email FROM users WHERE email='' || $1 || '' ").bind(field).fetch_all(&pool).await;
match found.unwrap(){
value if value.len()==0 =>return "This email is not in use".to_string(),
value if value.len()==3 => return "This email is already in use".to_string(),
_=>return "true".to_string(),
}
}
}