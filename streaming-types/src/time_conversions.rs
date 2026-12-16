use crate::frame_metadata_v2_generated::GpsTime;
use jiff::{
    Timestamp,
    civil::{Date, DateTime},
    tz::TimeZone,
};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum GpsTimeConversionError {
    #[error("GpsTime Component(s) Out of Range: {0:?}")]
    OutOfRangeComponent(GpsTime),
}

impl TryFrom<GpsTime> for Timestamp {
    type Error = GpsTimeConversionError;

    fn try_from(t: GpsTime) -> Result<Self, Self::Error> {
        if t.nanosecond() > 999 || t.microsecond() > 999 || t.millisecond() > 999 {
            return Err(GpsTimeConversionError::OutOfRangeComponent(t));
        }

        let subsec_nanosecond = (t.millisecond() as i32 * 1_000_000)
            + (t.microsecond() as i32 * 1_000)
            + (t.nanosecond() as i32);

        let date = Date::new(2000 + t.year() as i16, 1, 1)
            .and_then(|date| date.with().day_of_year(t.day() as i16).build())
            .map_err(|_| GpsTimeConversionError::OutOfRangeComponent(t))?;
        let datetime = DateTime::new(
            date.year(),
            date.month(),
            date.day(),
            t.hour() as i8,
            t.minute() as i8,
            t.second() as i8,
            subsec_nanosecond,
        )
        .map_err(|_| GpsTimeConversionError::OutOfRangeComponent(t))?;
        datetime
            .to_zoned(TimeZone::UTC)
            .map(|zoned| zoned.timestamp())
            .map_err(|_| GpsTimeConversionError::OutOfRangeComponent(t))
    }
}

impl From<Timestamp> for GpsTime {
    fn from(t: Timestamp) -> Self {
        let datetime = TimeZone::UTC.to_datetime(t);
        Self::new(
            (datetime.year() - 2000) as u8,
            datetime.day_of_year() as u16,
            datetime.hour() as u8,
            datetime.minute() as u8,
            datetime.second() as u8,
            (datetime.subsec_nanosecond() / 1_000_000) as u16,
            ((datetime.subsec_nanosecond() % 1_000_000) / 1_000) as u16,
            (datetime.subsec_nanosecond() % 1_000) as u16,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpstime_to_datetimeutc() {
        let t1 = GpsTime::new(22, 205, 14, 52, 22, 100, 200, 300);

        let t2: Timestamp = t1.try_into().unwrap();

        let datetime = TimeZone::UTC.to_datetime(t2);
        assert_eq!(datetime.year(), 2022);
        assert_eq!(datetime.month(), 7);
        assert_eq!(datetime.day(), 24);

        assert_eq!(datetime.hour(), 14);
        assert_eq!(datetime.minute(), 52);
        assert_eq!(datetime.second(), 22);

        assert_eq!(datetime.subsec_nanosecond(), 100200300);
    }

    #[test]
    fn datetimeutc_to_gpstime() {
        let t1 = DateTime::new(2022, 7, 24, 14, 52, 22, 100200300)
            .unwrap()
            .to_zoned(TimeZone::UTC)
            .unwrap()
            .timestamp();

        let t2: GpsTime = t1.into();

        assert_eq!(t2, GpsTime::new(22, 205, 14, 52, 22, 100, 200, 300));
    }

    #[test]
    fn gpstime_invalid_day() {
        let t1 = GpsTime::new(22, 366, 14, 52, 22, 100, 200, 300);
        let t2: Result<Timestamp, _> = t1.try_into();
        assert!(t2.is_err());
        let err = t2.unwrap_err();
        assert_eq!(
            format!("{err}"),
            format!("GpsTime Component(s) Out of Range: {0:?}", t1)
        );
    }

    #[test]
    fn gpstime_invalid_hour() {
        let t1 = GpsTime::new(22, 205, 24, 52, 22, 100, 200, 300);
        let t2: Result<Timestamp, _> = t1.try_into();
        assert!(t2.is_err());
        let err = t2.unwrap_err();
        assert_eq!(
            format!("{err}"),
            format!("GpsTime Component(s) Out of Range: {0:?}", t1)
        );
    }

    #[test]
    fn gpstime_invalid_minute() {
        let t1 = GpsTime::new(22, 205, 23, 80, 22, 100, 200, 300);
        let t2: Result<Timestamp, _> = t1.try_into();
        assert!(t2.is_err());
        let err = t2.unwrap_err();
        assert_eq!(
            format!("{err}"),
            format!("GpsTime Component(s) Out of Range: {0:?}", t1)
        );
    }

    #[test]
    fn gpstime_invalid_second() {
        let t1 = GpsTime::new(22, 205, 23, 22, 80, 100, 200, 300);
        let t2: Result<Timestamp, _> = t1.try_into();
        assert!(t2.is_err());
        let err = t2.unwrap_err();
        assert_eq!(
            format!("{err}"),
            format!("GpsTime Component(s) Out of Range: {0:?}", t1)
        );
    }

    #[test]
    fn gpstime_invalid_millisecond() {
        let t1 = GpsTime::new(22, 205, 23, 22, 4, 1000, 200, 300);
        let t2: Result<Timestamp, _> = t1.try_into();
        assert!(t2.is_err());
        let err = t2.unwrap_err();
        assert_eq!(
            format!("{err}"),
            format!("GpsTime Component(s) Out of Range: {0:?}", t1)
        );
    }

    #[test]
    fn gpstime_invalid_microsecond() {
        let t1 = GpsTime::new(22, 205, 23, 22, 4, 200, 1000, 300);
        let t2: Result<Timestamp, _> = t1.try_into();
        assert!(t2.is_err());
        let err = t2.unwrap_err();
        assert_eq!(
            format!("{err}"),
            format!("GpsTime Component(s) Out of Range: {0:?}", t1)
        );
    }

    #[test]
    fn gpstime_invalid_nanosecond() {
        let t1 = GpsTime::new(22, 205, 23, 22, 4, 200, 300, 1000);
        let t2: Result<Timestamp, _> = t1.try_into();
        assert!(t2.is_err());
        let err = t2.unwrap_err();
        assert_eq!(
            format!("{err}"),
            format!("GpsTime Component(s) Out of Range: {0:?}", t1)
        );
    }
}
