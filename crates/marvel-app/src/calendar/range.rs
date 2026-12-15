use chrono::{Datelike, Duration, Months, NaiveDate, Weekday};

pub const MAX_RANGE_DAYS: i64 = 366;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalendarView {
    Day,
    ThreeDay,
    WorkWeek,
    #[default]
    Week,
    Month,
    Year,
}

impl CalendarView {
    pub const ALL: [CalendarView; 6] = [
        CalendarView::Day,
        CalendarView::ThreeDay,
        CalendarView::WorkWeek,
        CalendarView::Week,
        CalendarView::Month,
        CalendarView::Year,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::ThreeDay => "3day",
            Self::WorkWeek => "workweek",
            Self::Week => "week",
            Self::Month => "month",
            Self::Year => "year",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Day => "Day",
            Self::ThreeDay => "3 Days",
            Self::WorkWeek => "Work Week",
            Self::Week => "Week",
            Self::Month => "Month",
            Self::Year => "Year",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|v| v.as_str() == value.trim().to_ascii_lowercase())
    }

    pub fn from_shortcut(key: &str) -> Option<Self> {
        let index: usize = key.parse().ok()?;
        Self::ALL.get(index.checked_sub(1)?).copied()
    }

    pub fn is_columns(&self) -> bool {
        matches!(
            self,
            Self::Day | Self::ThreeDay | Self::WorkWeek | Self::Week
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalendarTab {
    #[default]
    Comic,
    Movie,
    All,
}

impl CalendarTab {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Comic => "comic",
            Self::Movie => "movie",
            Self::All => "all",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "comic" | "comics" => Some(Self::Comic),
            "movie" | "movies" => Some(Self::Movie),
            "all" => Some(Self::All),
            _ => None,
        }
    }
}

pub fn visible_range(
    view: CalendarView,
    anchor: NaiveDate,
    week_start: Weekday,
) -> (NaiveDate, NaiveDate) {
    match view {
        CalendarView::Day => (anchor, anchor),
        CalendarView::ThreeDay => (anchor, anchor + Duration::days(2)),
        CalendarView::WorkWeek => {
            let monday = start_of_week(anchor, Weekday::Mon);
            (monday, monday + Duration::days(4))
        }
        CalendarView::Week => {
            let first = start_of_week(anchor, week_start);
            (first, first + Duration::days(6))
        }
        CalendarView::Month => {
            let first = start_of_week(first_of_month(anchor.year(), anchor.month()), week_start);
            (first, first + Duration::days(41))
        }
        CalendarView::Year => (
            first_of_month(anchor.year(), 1),
            first_of_month(anchor.year() + 1, 1) - Duration::days(1),
        ),
    }
}

pub fn step(view: CalendarView, anchor: NaiveDate, dir: i32) -> NaiveDate {
    let n = i64::from(dir);
    match view {
        CalendarView::Day => anchor + Duration::days(n),
        CalendarView::ThreeDay => anchor + Duration::days(3 * n),
        CalendarView::WorkWeek | CalendarView::Week => anchor + Duration::days(7 * n),
        CalendarView::Month => add_months(anchor, dir),
        CalendarView::Year => add_months(anchor, dir.saturating_mul(12)),
    }
}

pub fn month_grid(year: i32, month: u32, week_start: Weekday) -> [[NaiveDate; 7]; 6] {
    let first = start_of_week(first_of_month(year, month), week_start);
    std::array::from_fn(|w| std::array::from_fn(|d| first + Duration::days((w * 7 + d) as i64)))
}

pub fn start_of_week(date: NaiveDate, week_start: Weekday) -> NaiveDate {
    let offset = (7 + date.weekday().num_days_from_monday() as i64
        - week_start.num_days_from_monday() as i64)
        % 7;
    date - Duration::days(offset)
}

pub fn first_of_month(year: i32, month: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(NaiveDate::MIN)
}

fn add_months(date: NaiveDate, months: i32) -> NaiveDate {
    let shifted = if months >= 0 {
        date.checked_add_months(Months::new(months.unsigned_abs()))
    } else {
        date.checked_sub_months(Months::new(months.unsigned_abs()))
    };
    shifted.unwrap_or(date)
}

pub fn days_between(start: NaiveDate, end: NaiveDate) -> Vec<NaiveDate> {
    let mut days = Vec::new();
    let mut day = start;
    while day <= end && days.len() <= MAX_RANGE_DAYS as usize {
        days.push(day);
        day += Duration::days(1);
    }
    days
}

pub fn range_label(
    view: CalendarView,
    start: NaiveDate,
    end: NaiveDate,
    anchor: NaiveDate,
) -> String {
    match view {
        CalendarView::Month => anchor.format("%B %Y").to_string(),
        CalendarView::Year => anchor.format("%Y").to_string(),
        _ => span_label(start, end),
    }
}

pub fn span_label(start: NaiveDate, end: NaiveDate) -> String {
    if start == end {
        start.format("%a, %b %-d, %Y").to_string()
    } else if start.year() != end.year() {
        format!(
            "{} – {}",
            start.format("%b %-d, %Y"),
            end.format("%b %-d, %Y")
        )
    } else if start.month() != end.month() {
        format!(
            "{} – {}, {}",
            start.format("%b %-d"),
            end.format("%b %-d"),
            end.year()
        )
    } else {
        format!(
            "{} – {}, {}",
            start.format("%b %-d"),
            end.format("%-d"),
            end.year()
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CalendarParams {
    pub view: CalendarView,
    pub anchor: NaiveDate,
    pub explicit: Option<(NaiveDate, NaiveDate)>,
    pub tab: CalendarTab,
    pub variants: bool,
    pub character: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RawParams {
    pub view: String,
    pub date: String,
    pub start: String,
    pub end: String,
    pub tab: String,
    pub variants: String,
    pub character: String,
}

fn parse_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").ok()
}

fn valid_range(start: NaiveDate, end: NaiveDate) -> bool {
    start <= end && (end - start).num_days() < MAX_RANGE_DAYS
}

impl CalendarParams {
    pub fn defaults(today: NaiveDate) -> Self {
        Self {
            view: CalendarView::Week,
            anchor: today,
            explicit: None,
            tab: CalendarTab::Comic,
            variants: false,
            character: None,
        }
    }

    pub fn from_raw(raw: &RawParams, today: NaiveDate) -> (Self, bool) {
        let mut corrected = false;
        let mut check = |ok: bool| {
            if !ok {
                corrected = true;
            }
        };

        let view = if raw.view.is_empty() {
            CalendarView::Week
        } else {
            let parsed = CalendarView::parse(&raw.view);
            check(parsed.is_some());
            parsed.unwrap_or_default()
        };
        let anchor = if raw.date.is_empty() {
            today
        } else {
            let parsed = parse_date(&raw.date);
            check(parsed.is_some());
            parsed.unwrap_or(today)
        };
        let tab = if raw.tab.is_empty() {
            CalendarTab::Comic
        } else {
            let parsed = CalendarTab::parse(&raw.tab);
            check(parsed.is_some());
            parsed.unwrap_or_default()
        };
        let variants = match raw.variants.trim() {
            "" | "false" | "0" => false,
            "true" | "1" => true,
            _ => {
                check(false);
                false
            }
        };
        let explicit = match (raw.start.is_empty(), raw.end.is_empty()) {
            (true, true) => None,
            _ => match (parse_date(&raw.start), parse_date(&raw.end)) {
                (Some(s), Some(e)) if valid_range(s, e) => Some((s, e)),
                _ => {
                    check(false);
                    None
                }
            },
        };
        let character = Some(raw.character.trim().to_string()).filter(|c| !c.is_empty());

        (
            Self {
                view,
                anchor,
                explicit,
                tab,
                variants,
                character,
            },
            corrected,
        )
    }

    pub fn to_raw(&self) -> RawParams {
        let (start, end) = self
            .explicit
            .map(|(s, e)| (s.to_string(), e.to_string()))
            .unwrap_or_default();
        RawParams {
            view: self.view.as_str().to_string(),
            date: self.anchor.to_string(),
            start,
            end,
            tab: self.tab.as_str().to_string(),
            variants: self.variants.to_string(),
            character: self.character.clone().unwrap_or_default(),
        }
    }

    pub fn range(&self, week_start: Weekday) -> (NaiveDate, NaiveDate) {
        self.explicit
            .unwrap_or_else(|| visible_range(self.view, self.anchor, week_start))
    }

    pub fn label(&self, week_start: Weekday) -> String {
        match self.explicit {
            Some((s, e)) => span_label(s, e),
            None => {
                let (s, e) = self.range(week_start);
                range_label(self.view, s, e, self.anchor)
            }
        }
    }

    pub fn with_view(&self, view: CalendarView) -> Self {
        let anchor = match self.explicit {
            Some((s, _)) => s,
            None => self.anchor,
        };
        Self {
            view,
            anchor,
            explicit: None,
            ..self.clone()
        }
    }

    pub fn stepped(&self, dir: i32) -> Self {
        match self.explicit {
            Some((s, e)) => {
                let len = (e - s).num_days() + 1;
                let shift = Duration::days(len * i64::from(dir));
                Self {
                    explicit: Some((s + shift, e + shift)),
                    anchor: s + shift,
                    ..self.clone()
                }
            }
            None => Self {
                anchor: step(self.view, self.anchor, dir),
                ..self.clone()
            },
        }
    }

    pub fn today(&self, today: NaiveDate) -> Self {
        Self {
            anchor: today,
            explicit: None,
            ..self.clone()
        }
    }

    pub fn with_explicit(&self, start: NaiveDate, end: NaiveDate) -> Option<Self> {
        valid_range(start, end).then(|| Self {
            explicit: Some((start, end)),
            anchor: start,
            ..self.clone()
        })
    }

    pub fn with_tab(&self, tab: CalendarTab) -> Self {
        Self {
            tab,
            ..self.clone()
        }
    }

    pub fn toggled_variants(&self) -> Self {
        Self {
            variants: !self.variants,
            ..self.clone()
        }
    }

    pub fn apply_key(&self, key: &str, today: NaiveDate) -> Option<Self> {
        match key {
            "t" => Some(self.today(today)),
            "ArrowLeft" => Some(self.stepped(-1)),
            "ArrowRight" => Some(self.stepped(1)),
            "v" if self.tab != CalendarTab::Movie => Some(self.toggled_variants()),
            other => CalendarView::from_shortcut(other).map(|v| self.with_view(v)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn week_runs_sunday_to_saturday() {
        assert_eq!(
            visible_range(CalendarView::Week, d(2026, 12, 15), Weekday::Sun),
            (d(2026, 12, 13), d(2026, 12, 19))
        );
        assert_eq!(
            visible_range(CalendarView::Week, d(2026, 12, 13), Weekday::Sun),
            (d(2026, 12, 13), d(2026, 12, 19))
        );
        assert_eq!(
            visible_range(CalendarView::Week, d(2026, 12, 15), Weekday::Mon),
            (d(2026, 12, 14), d(2026, 12, 20))
        );
    }

    #[test]
    fn workweek_is_monday_to_friday_even_from_sunday() {
        assert_eq!(
            visible_range(CalendarView::WorkWeek, d(2026, 12, 19), Weekday::Sun),
            (d(2026, 12, 14), d(2026, 12, 18))
        );
        assert_eq!(
            visible_range(CalendarView::WorkWeek, d(2026, 12, 13), Weekday::Sun),
            (d(2026, 12, 7), d(2026, 12, 11))
        );
    }

    #[test]
    fn day_and_three_day() {
        assert_eq!(
            visible_range(CalendarView::Day, d(2026, 12, 15), Weekday::Sun),
            (d(2026, 12, 15), d(2026, 12, 15))
        );
        assert_eq!(
            visible_range(CalendarView::ThreeDay, d(2026, 12, 30), Weekday::Sun),
            (d(2026, 12, 30), d(2027, 1, 1))
        );
    }

    #[test]
    fn month_grid_is_six_weeks_starting_on_week_start() {
        let grid = month_grid(2026, 12, Weekday::Sun);
        assert_eq!(grid[0][0], d(2026, 11, 29));
        assert_eq!(grid[0][2], d(2026, 12, 1));
        assert_eq!(grid[5][6], d(2027, 1, 9));
        assert!(grid.iter().flatten().all(|_| true));
        assert_eq!(
            visible_range(CalendarView::Month, d(2026, 12, 15), Weekday::Sun),
            (d(2026, 11, 29), d(2027, 1, 9))
        );
    }

    #[test]
    fn year_covers_leap_years() {
        assert_eq!(
            visible_range(CalendarView::Year, d(2028, 6, 1), Weekday::Sun),
            (d(2028, 1, 1), d(2028, 12, 31))
        );
    }

    #[test]
    fn step_moves_by_view() {
        assert_eq!(step(CalendarView::Day, d(2026, 12, 31), 1), d(2027, 1, 1));
        assert_eq!(
            step(CalendarView::ThreeDay, d(2026, 12, 15), -1),
            d(2026, 12, 12)
        );
        assert_eq!(
            step(CalendarView::Week, d(2026, 12, 15), 1),
            d(2026, 12, 22)
        );
        assert_eq!(step(CalendarView::Month, d(2027, 1, 31), 1), d(2027, 2, 28));
        assert_eq!(
            step(CalendarView::Month, d(2027, 1, 15), -1),
            d(2026, 12, 15)
        );
        assert_eq!(step(CalendarView::Year, d(2028, 2, 29), 1), d(2029, 2, 28));
    }

    #[test]
    fn labels_match_marvel_style() {
        assert_eq!(
            span_label(d(2026, 12, 13), d(2026, 12, 19)),
            "Dec 13 – 19, 2026"
        );
        assert_eq!(
            span_label(d(2026, 11, 29), d(2026, 12, 5)),
            "Nov 29 – Dec 5, 2026"
        );
        assert_eq!(
            span_label(d(2026, 12, 27), d(2027, 1, 2)),
            "Dec 27, 2026 – Jan 2, 2027"
        );
        assert_eq!(
            span_label(d(2026, 12, 15), d(2026, 12, 15)),
            "Tue, Dec 15, 2026"
        );
        let p = CalendarParams {
            view: CalendarView::Month,
            ..CalendarParams::defaults(d(2026, 12, 15))
        };
        assert_eq!(p.label(Weekday::Sun), "December 2026");
    }

    #[test]
    fn empty_raw_params_are_defaults_without_correction() {
        let today = d(2026, 12, 15);
        let (p, corrected) = CalendarParams::from_raw(&RawParams::default(), today);
        assert!(!corrected);
        assert_eq!(p, CalendarParams::defaults(today));
    }

    #[test]
    fn bad_params_are_corrected() {
        let today = d(2026, 12, 15);
        let cases = [
            RawParams {
                view: "fortnight".into(),
                ..Default::default()
            },
            RawParams {
                date: "2026-13-40".into(),
                ..Default::default()
            },
            RawParams {
                tab: "games".into(),
                ..Default::default()
            },
            RawParams {
                variants: "maybe".into(),
                ..Default::default()
            },
            RawParams {
                start: "2026-12-20".into(),
                end: "2026-12-01".into(),
                ..Default::default()
            },
            RawParams {
                start: "2026-01-01".into(),
                end: "2027-06-01".into(),
                ..Default::default()
            },
            RawParams {
                start: "2026-01-01".into(),
                ..Default::default()
            },
        ];
        for raw in cases {
            let (p, corrected) = CalendarParams::from_raw(&raw, today);
            assert!(corrected, "{raw:?}");
            assert_eq!(p.explicit, None);
        }
    }

    #[test]
    fn raw_round_trip() {
        let today = d(2026, 12, 15);
        let raw = RawParams {
            view: "month".into(),
            date: "2026-12-01".into(),
            start: String::new(),
            end: String::new(),
            tab: "all".into(),
            variants: "true".into(),
            character: "abc".into(),
        };
        let (p, corrected) = CalendarParams::from_raw(&raw, today);
        assert!(!corrected);
        assert_eq!(p.to_raw(), raw);
    }

    #[test]
    fn explicit_range_overrides_view_until_view_is_picked() {
        let today = d(2026, 12, 15);
        let p = CalendarParams::defaults(today)
            .with_explicit(d(2026, 12, 1), d(2026, 12, 10))
            .unwrap();
        assert_eq!(p.range(Weekday::Sun), (d(2026, 12, 1), d(2026, 12, 10)));
        assert_eq!(p.label(Weekday::Sun), "Dec 1 – 10, 2026");
        let next = p.stepped(1);
        assert_eq!(next.range(Weekday::Sun), (d(2026, 12, 11), d(2026, 12, 20)));
        let month = p.with_view(CalendarView::Month);
        assert_eq!(month.explicit, None);
        assert_eq!(month.anchor, d(2026, 12, 1));
        assert!(p.with_explicit(d(2026, 12, 10), d(2026, 12, 1)).is_none());
    }

    #[test]
    fn shortcuts() {
        let today = d(2026, 12, 15);
        let p = CalendarParams::defaults(d(2026, 1, 1));
        assert_eq!(p.apply_key("t", today).unwrap().anchor, today);
        assert_eq!(
            p.apply_key("ArrowRight", today).unwrap().anchor,
            d(2026, 1, 8)
        );
        assert_eq!(p.apply_key("5", today).unwrap().view, CalendarView::Month);
        assert_eq!(p.apply_key("1", today).unwrap().view, CalendarView::Day);
        assert!(p.apply_key("v", today).unwrap().variants);
        assert!(p
            .with_tab(CalendarTab::Movie)
            .apply_key("v", today)
            .is_none());
        assert!(p.apply_key("7", today).is_none());
        assert!(p.apply_key("0", today).is_none());
    }
}
