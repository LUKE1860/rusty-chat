use std::cmp::Eq;
use std::cmp::PartialEq;
use time::Month;
use time::UtcDateTime;
//Struct for constructing time::Date;
//Eq and PartialEq derived for comparing between two dates: one from the input and one from utc
#[derive(Eq,PartialEq)]
pub struct Date {
    year: i32,
    month: Month,
    day: u8,
}
//function matches string representation of Month
fn match_month(month: &str) -> Month {
    match month {
        "Jan" => return Month::January,
        "Feb" => return Month::February,
        "Mar" => return Month::March,
        "Apr" => return Month::April,
        "May" => return Month::May,
        "Jun" => return Month::June,
        "Jul" => return Month::July,
        "Aug" => return Month::August,
        "Sep" => return Month::September,
        "Oct" => return Month::October,
        "Nov" => return Month::November,
        "Dec" => return Month::December,
        _ => todo!(),
    }
}
impl Date {
    //Constructor for Date
    pub fn from(date: String) -> Self {
        //length of the date can be zero if it wasn't filled then we create a date which can't be equal to dates in date picker
        if  date.len()==0{
            return Date{
                year:1800i32,
                month:Month::January,
                day:208
            };
        }
        //We split the date into three parts which consist of year,month and date.
        //the positions are inchangeable so we can use index numbers
        let time_vec: Vec<&str> = date.split(' ').collect();
        let year: i32 = time_vec[3].parse::<i32>().unwrap();
        let month: Month = match_month(time_vec[1]);
        let day = time_vec[2].parse::<u8>().unwrap();
        Date {
            year: year,
            month: month,
            day: day,
        }
    }
    //will be removed in next patch.
    //constructs a new instance of Date from a UtcDateTime
    pub fn from_utc(date: UtcDateTime) -> Self {
        //we can't call to_string in parsed date because value is freed
        let main_date:String= date.to_string();
        let parsed_date: Vec<&str> = main_date.split(" ").collect();
        let stringed_date:String = parsed_date[0].to_string();
        let date_string: Vec<&str> = stringed_date.split("-").collect();
        let year:i32 = date_string[0].trim().parse::<i32>().unwrap();
        //Utc uses numbers for months so we can use try_from to easily transform it into Month
        let month: Month = Month::try_from(date_string[1].trim().parse::<u8>().unwrap()).unwrap();
        let day = date_string[2].trim().parse::<u8>().unwrap();
        Date {
            year: year,
            month: month,
            day: day,
        }
    }
    //Returns a struct as tuple to easily create Date in user.rs
    pub fn return_as_tuple(self) -> (i32, Month, u8) {
        return (self.year, self.month, self.day);
    }
    pub fn return_year(&self)->i32{
        return self.year;
    }
}
