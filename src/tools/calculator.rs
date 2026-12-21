//! Session-local calculator model.
#[derive(Default)]
pub struct Calculator {
    pub display: String,
    history: String,
    last_operation: Option<char>,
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
    pub fn expression(&self) -> String {
        if let Some((_, op)) = self.pending {
            self.operation_expression(op, (!self.replace).then(|| self.value()))
        } else {
            self.history.clone()
        }
    }
    fn operation_expression(&self, op: char, right: Option<&str>) -> String {
        // Arithmetic runs left to right. Group the accumulated sum or
        // difference before displaying a following multiplication or division.
        let left = if matches!(self.last_operation, Some('+' | '-')) && matches!(op, '*' | '/') {
            format!("({})", self.history)
        } else {
            self.history.clone()
        };
        let mut text = format!("{left} {}", symbol(op));
        if let Some(right) = right {
            text.push(' ');
            text.push_str(right);
        }
        text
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
                    self.history.clear();
                    self.last_operation = None;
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
                if self.pending.is_none() {
                    self.history.clear();
                    self.last_operation = None;
                }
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
                        // Cancel residue at the precision of the operands (for example
                        // 0.1 + 0.2 - 0.3). A fixed absolute cutoff would erase
                        // legitimate small results such as 1 / 10_000_000_000.
                        if matches!(op, '+' | '-')
                            && a.is_finite()
                            && b.is_finite()
                            && value.abs() <= f64::EPSILON * a.abs().max(b.abs())
                        {
                            value = 0.;
                        }
                        self.history = self.operation_expression(op, Some(self.value()));
                        self.last_operation = Some(op);
                    }
                } else if key != '=' {
                    self.history = self.value().to_owned();
                    self.last_operation = None;
                } else if !self.replace {
                    self.history = format!("{} =", self.value());
                    self.last_operation = None;
                }
                self.display = Self::format(value);
                self.replace = true;
                if key != '=' && value.is_finite() {
                    self.pending = Some((value, key));
                } else if key == '=' && self.last_operation.take().is_some() {
                    self.history.push_str(" =");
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
            ("C0.1+0.2-0.3=", "0"),
            ("C0.3-0.1-0.2=", "0"),
            ("C0.1-0.3+0.2=", "0"),
            ("C0.0000000002-0.0000000001=", "1.000000e-10"),
            ("C1/10000000000=", "1.000000e-10"),
            ("C1/3*3=", "1"),
        ] {
            for k in keys.chars() {
                c.key(k)
            }
            assert_eq!(c.value(), answer);
        }
    }

    #[test]
    fn expression_tracks_live_input_and_completed_left_to_right_operations() {
        let mut c = Calculator::default();
        for (keys, value, expression) in [
            ("0.1+0.2-0.3", "0.3", "0.1 + 0.2 − 0.3"),
            ("=", "0", "0.1 + 0.2 − 0.3 ="),
            ("+5=", "5", "0 + 5 ="),
            ("2+3*2=", "10", "(2 + 3) × 2 ="),
            ("C2+3+*2=", "10", "(2 + 3) × 2 ="),
            ("C9-42←=", "5", "9 − 4 ="),
            ("C10+25%=", "10.25", "10 + 0.25 ="),
            ("C6/0=", "Error", "6 ÷ 0 ="),
            ("7", "7", ""),
            ("C", "0", ""),
        ] {
            for key in keys.chars() {
                c.key(key);
            }
            assert_eq!(c.value(), value);
            assert_eq!(c.expression(), expression);
        }
    }
}
