//! Session-local calculator model.
#[derive(Default)]
pub struct Calculator {
    pub display: String,
    pub history: String,
    pub pending: Option<(f64, char)>,
    replace: bool,
}
impl Calculator {
    pub fn value(&self) -> &str {
        if self.display.is_empty() {
            "0"
        } else {
            &self.display
        }
    }
    fn format(n: f64) -> String {
        if !n.is_finite() {
            return "Error".into();
        }
        if n.abs() >= 1e12 || (n != 0. && n.abs() < 1e-8) {
            return format!("{n:.6e}");
        }
        format!("{n:.9}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .into()
    }
    pub fn key(&mut self, key: char) {
        if key == 'C' || self.display == "Error" {
            *self = Self::default();
            if key == 'C' {
                return;
            }
        }
        if key.is_ascii_digit() || key == '.' {
            if self.replace {
                self.display.clear();
                self.replace = false;
                if self.pending.is_none() {
                    self.history.clear()
                }
            }
            if self.display.len() >= 12 {
                return;
            }
            if key == '.' {
                if self.display.contains('.') {
                    return;
                }
                if self.display.is_empty() {
                    self.display.push('0')
                }
            } else if self.display == "0" {
                self.display.clear()
            }
            self.display.push(key);
            return;
        }
        let b = self.value().parse::<f64>().unwrap_or_default();
        match key {
            '←' => {
                if !self.replace {
                    self.display.pop();
                    if self.display == "-" {
                        self.display.clear()
                    }
                }
            }
            '±' | '%' => {
                self.display = Self::format(if key == '±' { -b } else { b / 100. });
                self.replace = false
            }
            '+' | '-' | '*' | '/' | '=' => {
                let mut value = b;
                if let Some((a, op)) = self.pending.take() {
                    if self.replace && key != '=' {
                        value = a
                    } else {
                        value = match op {
                            '+' => a + b,
                            '-' => a - b,
                            '*' => a * b,
                            _ => a / b,
                        };
                        self.history =
                            format!("{} {} {} =", Self::format(a), symbol(op), self.value());
                    }
                }
                self.display = Self::format(value);
                self.replace = true;
                if key != '=' && value.is_finite() {
                    self.pending = Some((value, key));
                    self.history = format!("{} {}", self.display, symbol(key));
                }
            }
            _ => {}
        }
    }
}
pub fn symbol(c: char) -> char {
    match c {
        '*' => '×',
        '/' => '÷',
        '-' => '−',
        _ => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculator_inputs_and_error_recovery() {
        let mut c = Calculator::default();
        for (keys, answer) in [
            ("12.5*4=", "50"),
            ("C2+3*2=", "10"),
            ("C6/0=", "Error"),
            ("9-4=", "5"),
            ("C55←±", "-5"),
            ("C25%", "0.25"),
        ] {
            for k in keys.chars() {
                c.key(k)
            }
            assert_eq!(c.value(), answer);
        }
    }
}
