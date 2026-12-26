pub struct Formaters;

impl Formaters {
    pub fn format_bytes(bytes: u64) -> String {

        const KB: f64 = 1024.0;
        const MB: f64 = KB * 1024.0;
        const GB: f64 = MB * 1024.0;
        const TB: f64 = GB * 1024.0;

        let value = bytes as f64;

        if value < KB {
            format!("{bytes} B")
        } else if value < MB {
            format!("{:.1} KB", value / KB)
        } else if value < GB {
            format!("{:.1} MB", value / MB)
        } else if value < TB {
            format!("{:.1} GB", value / GB)
        } else {
            format!("{:.1} TB", value / TB)
        }

    }

    pub fn format_ms(ms: f64) -> String {
        if ms < 0.001 {
            format!("{:.1} ns", ms * 1_000_000.0)
        } else if ms < 1.0 {
            format!("{:.1} us", ms * 1000.0)
        } else if ms < 1000.0 {
            format!("{:.2} ms", ms)
        } else {
            format!("{:.2} s", ms / 1000.0)
        }
    }

    pub fn format_number(value: u64) -> String {
        if value >= 1_000_000_000 {
            format!("{:.1} B", value as f64 / 1_000_000_000.0)
        } else if value >= 1_000_000 {
            format!("{:.1} M", value as f64 / 1_000_000.0)
        } else if value >= 1_000 {
            format!("{:.1} K", value as f64 / 1_000.0)
        } else {
            value.to_string()
        }
    }

    pub fn format_percent(value: f32) -> String {
        format!("{:.1}%", value * 100.0)
    }
}
