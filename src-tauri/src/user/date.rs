use std::cmp::Eq;
use std::cmp::PartialEq;
use time::Month;
use time::UtcDateTime;

#[derive(Eq,Debug,PartialEq,Clone)]
pub struct Date {
    year: i32,
    month: Month,
    day: u8,
}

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
    pub fn from(date: String) -> Self {
        if  date.len()==0{
            return Date{
                year:1800i32,
                month:Month::January,
                day:208
            };
        }
        let mut time_vec: Vec<&str> = date.split(' ').collect();
        let year: i32 = time_vec[3].parse::<i32>().unwrap();
        let month: Month = match_month(time_vec[1]);
        let day = time_vec[2].parse::<u8>().unwrap();
        Date {
            year: year,
            month: month,
            day: day,
        }
    }
    pub fn from_utc(date: UtcDateTime) -> Self {
        let main_date = date.to_string();
        let parsed_date: Vec<&str> = main_date.split(" ").collect();
        let stringed_date = parsed_date[0].to_string();
        let date_string: Vec<&str> = stringed_date.split("-").collect();
        let year = date_string[0].trim().parse::<i32>().unwrap();
        let month: Month = Month::try_from(date_string[1].trim().parse::<u8>().unwrap()).unwrap();
        let day = date_string[2].trim().parse::<u8>().unwrap();
        Date {
            year: year,
            month: month,
            day: day,
        }
    }
    pub fn return_as_tuple(self) -> (i32, Month, u8) {
        return (self.year, self.month, self.day);
    }
}
