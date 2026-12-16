use serde::Serialize;
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Usage {
    pub caps: [u32; 3],
    pub spent: [u32; 3],
    pub tokens: u32,
    #[serde(skip)]
    day: u32,
    #[serde(skip)]
    month: u32,
}
impl Default for Usage {
    fn default() -> Self {
        Self {
            caps: [20, 200, 1000],
            spent: [0; 3],
            tokens: 0,
            day: 0,
            month: 0,
        }
    }
}
impl Usage {
    pub fn reset_session(&mut self) {
        self.spent[0] = 0;
        self.tokens = 0
    }
    pub fn period(&mut self, day: u32, month: u32) {
        if self.day != day || self.month != month {
            self.day = day;
            self.spent[1] = 0
        }
        if self.month != month {
            self.month = month;
            self.spent[2] = 0
        }
    }
    pub fn capped(&self) -> bool {
        self.spent.iter().zip(self.caps).any(|(v, c)| *v >= c)
    }
    pub fn reserve(&mut self, bytes: usize) -> Option<Vec<String>> {
        if self.capped() {
            return None;
        }
        self.tokens += (bytes as u32).div_ceil(4);
        let mut alerts = vec![];
        for (i, name) in ["Session", "Daily", "Monthly"].iter().enumerate() {
            let spent = &mut self.spent[i];
            *spent += 1;
            for threshold in [50, 80, 100] {
                if (*spent - 1) * 100 < self.caps[i] * threshold
                    && *spent * 100 >= self.caps[i] * threshold
                {
                    alerts.push(format!("{name} budget reached {threshold}%"))
                }
            }
        }
        Some(alerts)
    }
}
