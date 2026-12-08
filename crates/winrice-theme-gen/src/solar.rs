use std::path::Path;

const UNIX_EPOCH_JULIAN_DAY: f64 = 2_440_587.5;
const J2000_JULIAN_DAY: f64 = 2_451_545.0;
const SECONDS_PER_DAY: f64 = 86_400.0;
const SUN_ALTITUDE_AT_HORIZON: f64 = -0.833;
const EARTH_AXIAL_TILT: f64 = 23.4397;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SunDay {
    Normal { sunrise: i64, sunset: i64 },
    PolarDay,
    PolarNight,
}

impl SunDay {
    pub fn is_daylight(&self, unix_seconds: i64) -> bool {
        match *self {
            SunDay::Normal { sunrise, sunset } => (sunrise..sunset).contains(&unix_seconds),
            SunDay::PolarDay => true,
            SunDay::PolarNight => false,
        }
    }
}

fn julian_to_unix(julian_day: f64) -> i64 {
    ((julian_day - UNIX_EPOCH_JULIAN_DAY) * SECONDS_PER_DAY).round() as i64
}

pub fn sun_day(latitude: f64, longitude: f64, unix_seconds: i64) -> SunDay {
    let julian_date = unix_seconds as f64 / SECONDS_PER_DAY + UNIX_EPOCH_JULIAN_DAY;
    let local_noon_offset = longitude / 360.0;
    let day_number = (julian_date - J2000_JULIAN_DAY + 0.0008 + local_noon_offset).round();
    let mean_solar_time = day_number - local_noon_offset;
    let mean_anomaly = (357.5291 + 0.985_600_28 * mean_solar_time).rem_euclid(360.0);
    let mean_anomaly_radians = mean_anomaly.to_radians();
    let center = 1.9148 * mean_anomaly_radians.sin()
        + 0.02 * (2.0 * mean_anomaly_radians).sin()
        + 0.0003 * (3.0 * mean_anomaly_radians).sin();
    let ecliptic_longitude = (mean_anomaly + center + 180.0 + 102.9372).rem_euclid(360.0);
    let ecliptic_radians = ecliptic_longitude.to_radians();
    let transit = J2000_JULIAN_DAY + mean_solar_time + 0.0053 * mean_anomaly_radians.sin()
        - 0.0069 * (2.0 * ecliptic_radians).sin();
    let declination_sine = ecliptic_radians.sin() * EARTH_AXIAL_TILT.to_radians().sin();
    let declination_cosine = (1.0 - declination_sine * declination_sine).sqrt();
    let latitude_radians = latitude.to_radians();
    let hour_angle_cosine = (SUN_ALTITUDE_AT_HORIZON.to_radians().sin()
        - latitude_radians.sin() * declination_sine)
        / (latitude_radians.cos() * declination_cosine);
    if hour_angle_cosine < -1.0 {
        return SunDay::PolarDay;
    }
    if hour_angle_cosine > 1.0 {
        return SunDay::PolarNight;
    }
    let half_day = hour_angle_cosine.acos().to_degrees() / 360.0;
    SunDay::Normal {
        sunrise: julian_to_unix(transit - half_day),
        sunset: julian_to_unix(transit + half_day),
    }
}

pub fn parse_zone_coordinates(raw: &str) -> Option<(f64, f64)> {
    let split = raw
        .char_indices()
        .skip(1)
        .find(|(_, character)| matches!(character, '+' | '-'))?
        .0;
    let (latitude_raw, longitude_raw) = raw.split_at(split);
    Some((
        parse_sexagesimal(latitude_raw, 2)?,
        parse_sexagesimal(longitude_raw, 3)?,
    ))
}

fn parse_sexagesimal(raw: &str, degree_digits: usize) -> Option<f64> {
    let sign = match raw.chars().next()? {
        '+' => 1.0,
        '-' => -1.0,
        _ => return None,
    };
    let digits = &raw[1..];
    if !digits.chars().all(|character| character.is_ascii_digit()) {
        return None;
    }
    if digits.len() != degree_digits + 2 && digits.len() != degree_digits + 4 {
        return None;
    }
    let degrees: f64 = digits[..degree_digits].parse().ok()?;
    let minutes: f64 = digits[degree_digits..degree_digits + 2].parse().ok()?;
    let seconds: f64 = if digits.len() == degree_digits + 4 {
        digits[degree_digits + 2..].parse().ok()?
    } else {
        0.0
    };
    Some(sign * (degrees + minutes / 60.0 + seconds / 3_600.0))
}

pub fn find_zone_coordinates(zone_table: &str, zone_name: &str) -> Option<(f64, f64)> {
    zone_table
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|columns| columns.get(2).is_some_and(|zone| *zone == zone_name))
        .and_then(|columns| parse_zone_coordinates(columns.get(1)?))
}

pub fn system_zone_name(localtime_link: &Path) -> Option<String> {
    if let Ok(zone) = std::env::var("TZ") {
        let zone = zone.trim_start_matches(':');
        if !zone.is_empty() && !zone.starts_with('/') {
            return Some(zone.to_owned());
        }
    }
    let target = std::fs::read_link(localtime_link).ok()?;
    let text = target.to_str()?;
    let (_, zone) = text.split_once("zoneinfo/")?;
    Some(zone.to_owned())
}

pub fn system_coordinates() -> Option<(f64, f64)> {
    let zone = system_zone_name(Path::new("/etc/localtime"))?;
    for table in [
        "/usr/share/zoneinfo/zone1970.tab",
        "/usr/share/zoneinfo/zone.tab",
    ] {
        let Ok(contents) = std::fs::read_to_string(table) else {
            continue;
        };
        if let Some(coordinates) = find_zone_coordinates(&contents, &zone) {
            return Some(coordinates);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONDON: (f64, f64) = (51.5074, -0.1278);
    const MIDSUMMER_2024_NOON_UTC: i64 = 1_718_971_200;
    const MIDWINTER_2024_NOON_UTC: i64 = 1_734_782_400;

    fn assert_near(actual: i64, expected: i64) {
        assert!(
            (actual - expected).abs() <= 300,
            "{actual} differs from {expected} by {}s",
            (actual - expected).abs()
        );
    }

    #[test]
    fn london_midsummer_matches_almanac() {
        let SunDay::Normal { sunrise, sunset } =
            sun_day(LONDON.0, LONDON.1, MIDSUMMER_2024_NOON_UTC)
        else {
            panic!("expected a normal day");
        };
        assert_near(sunrise, 1_718_941_380);
        assert_near(sunset, 1_719_001_260);
    }

    #[test]
    fn london_midwinter_matches_almanac() {
        let SunDay::Normal { sunrise, sunset } =
            sun_day(LONDON.0, LONDON.1, MIDWINTER_2024_NOON_UTC)
        else {
            panic!("expected a normal day");
        };
        assert_near(sunrise, 1_734_768_240);
        assert_near(sunset, 1_734_796_380);
        assert!(SunDay::Normal { sunrise, sunset }.is_daylight(MIDWINTER_2024_NOON_UTC));
        assert!(!SunDay::Normal { sunrise, sunset }.is_daylight(sunset + 60));
    }

    #[test]
    fn arctic_has_polar_day_and_night() {
        assert_eq!(
            sun_day(78.22, 15.65, MIDSUMMER_2024_NOON_UTC),
            SunDay::PolarDay
        );
        assert_eq!(
            sun_day(78.22, 15.65, MIDWINTER_2024_NOON_UTC),
            SunDay::PolarNight
        );
    }

    #[test]
    fn parses_zone_table_coordinates() {
        let (latitude, longitude) = parse_zone_coordinates("+4852+00220").unwrap();
        assert!((latitude - 48.8667).abs() < 0.001);
        assert!((longitude - 2.3333).abs() < 0.001);
        let (latitude, longitude) = parse_zone_coordinates("-334652+1511311").unwrap();
        assert!((latitude + 33.7811).abs() < 0.001);
        assert!((longitude - 151.2197).abs() < 0.001);
        assert!(parse_zone_coordinates("4852+00220").is_none());
        let table = "# comment\nFR,MC\t+4852+00220\tEurope/Paris\n";
        assert!(find_zone_coordinates(table, "Europe/Paris").is_some());
        assert!(find_zone_coordinates(table, "Europe/Rome").is_none());
    }
}
