pub mod range;

pub use range::{
    days_between, month_grid, span_label, step, visible_range, CalendarParams, CalendarTab,
    CalendarView, RawParams,
};

pub fn today() -> chrono::NaiveDate {
    chrono::Local::now().date_naive()
}
