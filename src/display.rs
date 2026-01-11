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
    format!("{}x{}", w, h)
}

pub fn round_to_standard_aspect_ratio(width: u64, height: u64) -> String {
    let ratio = width as f64 / height as f64;

    let standard_ratios = [
        (4.0 / 3.0, "4x3"),      // 1.333...
        (16.0 / 10.0, "16x10"),  // 1.6
        (16.0 / 9.0, "16x9"),    // 1.777...
        (21.0 / 9.0, "21x9"),    // 2.333...
        (32.0 / 9.0, "32x9"),    // 3.555...
    ];

    let (_, closest) = standard_ratios
        .iter()
        .map(|(r, name)| ((ratio - r).abs(), *name))
        .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap())
        .unwrap();

    closest.to_string()
}

pub fn get_primary_display_aspect_ratio(use_standard: bool) -> Option<String> {
    unsafe {
        let main_display_id = CGMainDisplayID();
        let display = CGDisplay::new(main_display_id);

        let width = display.pixels_wide() as u64;
        let height = display.pixels_high() as u64;

        if width == 0 || height == 0 {
            return None;
        }

        if use_standard {
            Some(round_to_standard_aspect_ratio(width, height))
        } else {
            Some(get_aspect_ratio_string(width, height))
        }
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
        assert_eq!(get_aspect_ratio_string(1920, 1080), "16x9");
        assert_eq!(get_aspect_ratio_string(2560, 1600), "8x5");
        assert_eq!(get_aspect_ratio_string(3840, 2160), "16x9");
        assert_eq!(get_aspect_ratio_string(3440, 1440), "43x18");
        assert_eq!(get_aspect_ratio_string(2560, 1440), "16x9");
        assert_eq!(get_aspect_ratio_string(1920, 1200), "8x5");
    }

    #[test]
    fn test_common_aspect_ratios() {
        assert_eq!(get_aspect_ratio_string(1024, 768), "4x3");
        assert_eq!(get_aspect_ratio_string(1280, 800), "8x5");
        assert_eq!(get_aspect_ratio_string(1366, 768), "683x384");
        assert_eq!(get_aspect_ratio_string(1600, 900), "16x9");
        assert_eq!(get_aspect_ratio_string(1680, 1050), "8x5");
        assert_eq!(get_aspect_ratio_string(1920, 1080), "16x9");
        assert_eq!(get_aspect_ratio_string(2560, 1080), "64x27");
    }

    #[test]
    fn test_round_to_standard_aspect_ratio() {
        // Exact matches
        assert_eq!(round_to_standard_aspect_ratio(1920, 1080), "16x9");
        assert_eq!(round_to_standard_aspect_ratio(2560, 1600), "16x10");
        assert_eq!(round_to_standard_aspect_ratio(1024, 768), "4x3");
        assert_eq!(round_to_standard_aspect_ratio(3440, 1440), "21x9");
        assert_eq!(round_to_standard_aspect_ratio(5120, 1440), "32x9");

        // Close approximations should round
        assert_eq!(round_to_standard_aspect_ratio(1366, 768), "16x9"); // 683:384 ≈ 1.78
        assert_eq!(round_to_standard_aspect_ratio(1280, 800), "16x10"); // 8:5 = 1.6
        assert_eq!(round_to_standard_aspect_ratio(1680, 1050), "16x10"); // 8:5 = 1.6
        assert_eq!(round_to_standard_aspect_ratio(2560, 1080), "21x9"); // 64:27 ≈ 2.37

        // Edge cases
        assert_eq!(round_to_standard_aspect_ratio(1600, 1200), "4x3"); // Exact 4:3
        assert_eq!(round_to_standard_aspect_ratio(3840, 2160), "16x9"); // 4K
        assert_eq!(round_to_standard_aspect_ratio(2560, 1440), "16x9"); // 1440p
    }
}
