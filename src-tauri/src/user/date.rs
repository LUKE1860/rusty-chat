use time::Month;
use time::UtcDateTime;
use std::cmp::Eq;
use std::cmp::PartialEq;

//2025-09-23 12:39:14.112576 +00
#[derive(Eq,PartialEq)]
pub struct Date{
    year:i32,
    month:Month,
    day:u8,
}

fn match_month(month:&str)->Month{
    match month{
        "01"=> return Month::January,
        "02"=> return Month::February,
        "03"=> return Month::March,
        "04"=> return Month::April,
        "05"=> return Month::May,
        "06"=> return Month::June,
        "07"=> return Month::July,
        "08"=> return Month::August,
        "09"=> return Month::September,
        "10"=> return Month::October,
        "11"=> return Month::November,
        "12"=>return Month::December,
        _=>todo!(),
    }
}
impl Date{
pub fn from(date:String)->Self{
let mut time_index:Vec<&str>=date.split('T').collect();
let mut actual_index:Vec<&str>=time_index[0].split("-").collect();
let year:i32=actual_index[0].parse::<i32>().unwrap();
let month:Month=match_month(actual_index[1]);
let day=actual_index[2].parse::<u8>().unwrap();
Date{
    year:year,
    month:month,
    day:day,
}
}
pub  fn from_utc(date:UtcDateTime)->Self{
    let main_date=date.to_string();
    let parsed_date:Vec<&str>=main_date.split(" ").collect();
    let stringed_date=parsed_date[0].to_string();
    let date_string:Vec<&str>=stringed_date.split("-").collect();
    let year=date_string[0].trim().parse::<i32>().unwrap();
    let month:Month=Month::try_from(date_string[1].trim().parse::<u8>().unwrap()).unwrap();
    let day=date_string[2].trim().parse::<u8>().unwrap();
    Date{
        year:year,
        month:month,
        day:day,
    }
}
pub fn return_as_tuple(self)->(i32,Month,u8){
    return (self.year,self.month,self.day);
}
}