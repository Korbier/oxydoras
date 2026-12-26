use std::time::{Instant};

pub struct TimeUtils;

impl TimeUtils {

    pub fn current_time_millis() -> Instant {
        Instant::now()
    }

}