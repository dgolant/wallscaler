use core_graphics::display::{CGDisplay, CGMainDisplayID};

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}

pub fn get_aspect_ratio_string(width: u64, height: u64) -> String {
    let divisor = gcd(width, height);
    let w = width / divisor;
    let h = height / divisor;
    format!("{}:{}", w, h)
}

pub fn get_primary_display_aspect_ratio() -> Option<String> {
    unsafe {
        let main_display_id = CGMainDisplayID();
        let display = CGDisplay::new(main_display_id);

        let width = display.pixels_wide() as u64;
        let height = display.pixels_high() as u64;

        if width == 0 || height == 0 {
            return None;
        }

        Some(get_aspect_ratio_string(width, height))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gcd() {
        assert_eq!(gcd(8, 12), 4);
        assert_eq!(gcd(1920, 1080), 120);
        assert_eq!(gcd(2560, 1600), 320);
        assert_eq!(gcd(3440, 1440), 80);
    }

    #[test]
    fn test_get_aspect_ratio_string() {
        assert_eq!(get_aspect_ratio_string(1920, 1080), "16:9");
        assert_eq!(get_aspect_ratio_string(2560, 1600), "8:5");
        assert_eq!(get_aspect_ratio_string(3840, 2160), "16:9");
        assert_eq!(get_aspect_ratio_string(3440, 1440), "43:18");
        assert_eq!(get_aspect_ratio_string(2560, 1440), "16:9");
        assert_eq!(get_aspect_ratio_string(1920, 1200), "8:5");
    }

    #[test]
    fn test_common_aspect_ratios() {
        assert_eq!(get_aspect_ratio_string(1024, 768), "4:3");
        assert_eq!(get_aspect_ratio_string(1280, 800), "8:5");
        assert_eq!(get_aspect_ratio_string(1366, 768), "683:384");
        assert_eq!(get_aspect_ratio_string(1600, 900), "16:9");
        assert_eq!(get_aspect_ratio_string(1680, 1050), "8:5");
        assert_eq!(get_aspect_ratio_string(1920, 1080), "16:9");
        assert_eq!(get_aspect_ratio_string(2560, 1080), "64:27");
    }
}
