//! This module contains the calculator logic for the full RPN calculator.

use std::{
    f64,
    fmt::{self, Display, Formatter},
};

use anyhow::{Result, bail};
use slint::SharedString;

use crate::MAX_DIGITS;

/// Enum to hold all the allowed characters that can be added to current number.
#[derive(Copy, Clone, Debug)]
pub enum AllowedCharacters {
    Zero,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Decimal,
    Exponent,
    SignChange,
}

impl From<&str> for AllowedCharacters {
    fn from(s: &str) -> Self {
        match s {
            "0" => AllowedCharacters::Zero,
            "1" => AllowedCharacters::One,
            "2" => AllowedCharacters::Two,
            "3" => AllowedCharacters::Three,
            "4" => AllowedCharacters::Four,
            "5" => AllowedCharacters::Five,
            "6" => AllowedCharacters::Six,
            "7" => AllowedCharacters::Seven,
            "8" => AllowedCharacters::Eight,
            "9" => AllowedCharacters::Nine,
            "." => AllowedCharacters::Decimal,
            "E" => AllowedCharacters::Exponent,
            "+/-" => AllowedCharacters::SignChange,
            _ => panic!("Invalid character: {}", s),
        }
    }
}

impl Display for AllowedCharacters {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            AllowedCharacters::Zero => write!(f, "0"),
            AllowedCharacters::One => write!(f, "1"),
            AllowedCharacters::Two => write!(f, "2"),
            AllowedCharacters::Three => write!(f, "3"),
            AllowedCharacters::Four => write!(f, "4"),
            AllowedCharacters::Five => write!(f, "5"),
            AllowedCharacters::Six => write!(f, "6"),
            AllowedCharacters::Seven => write!(f, "7"),
            AllowedCharacters::Eight => write!(f, "8"),
            AllowedCharacters::Nine => write!(f, "9"),
            AllowedCharacters::Decimal => write!(f, "."),
            AllowedCharacters::Exponent => write!(f, "E"),
            AllowedCharacters::SignChange => write!(f, "+/-"),
        }
    }
}

/// Structure to hold the current number in a string representation and return it.
#[derive(Debug, Default)]
struct CurrentNumber {
    number_str: String,
}

impl CurrentNumber {
    /// Add a character to the current number.
    ///
    /// Returns a result holding the formatted string or an error if the character is invalid with
    /// more details on why it is invalid.
    fn add_character(&mut self, c: AllowedCharacters) -> Result<String> {
        match c {
            AllowedCharacters::Decimal => {
                if self.number_str.contains("E") {
                    bail!("Cannot add a decimal point to the exponent");
                } else if self.number_str.contains(".") {
                    bail!("Number already contains a decimal point");
                }
            }
            AllowedCharacters::Exponent => {
                if self.number_str.contains("E") {
                    bail!("Number already contains an exponent");
                }
            }
            AllowedCharacters::SignChange => {
                if let Some(index) = self.number_str.find("E") {
                    // sign for exponent
                    let part = &self.number_str[index + 1..];
                    if part.is_empty() {
                        self.number_str.push('-');
                    } else if part.starts_with("-") {
                        self.number_str.remove(index + 1);
                    } else {
                        self.number_str.insert(index + 1, '-');
                    }
                } else if self.number_str.starts_with("-") {
                    // sign for number
                    self.number_str.remove(0);
                } else {
                    self.number_str.insert(0, '-');
                }
                return Ok(self.get_formatted_string());
            }
            _ => (),
        }
        self.number_str.push_str(&format!("{c}"));
        Ok(self.get_formatted_string())
    }

    /// Remove one character from the end of the current value
    ///
    /// This is used when backspace is pressed. If no characters are present, just leave the string
    /// as it is.
    fn remove_one_character(&mut self) {
        if !self.number_str.is_empty() {
            let _ = self.number_str.pop();
        }
    }

    /// Set to zero
    fn set_to_zero(&mut self) {
        self.number_str = "0".into();
    }

    // Set the current value to a given value
    fn set_to_value(&mut self, val: f64) {
        self.number_str = format!("{}", val);
    }

    /// Create a formatted string and return it.
    fn get_formatted_string(&self) -> String {
        self.number_str.clone()
    }

    /// Get the value of the current number as a float.
    pub fn get_value(&self) -> Result<f64> {
        //FIXME: Needs to be able to return good values on entries like `1.23E-` and `1.23E`->1.23
        if self.number_str.is_empty() {
            return Ok(0.0);
        }
        Ok(self.number_str.parse::<f64>()?)
    }
}

/// Enum to hold all operations that can be performed on the stack.
#[derive(Clone, Debug, PartialEq)]
pub enum Operations {
    Add,
    Subtract,
    Multiply,
    Divide,
    SwapXY,
    Sin,
    Cos,
    Tan,
    ASin,
    ACos,
    ATan,
    Squared,
    SquareRoot,
    PowerYX,
    XRootY,
    Ln,
    Log10,
    ExpX,
    Power10X,
    OneOverX,
}

impl From<SharedString> for Operations {
    fn from(value: SharedString) -> Self {
        match value.as_str() {
            "+" => Operations::Add,
            "-" => Operations::Subtract,
            "*" => Operations::Multiply,
            "/" => Operations::Divide,
            "x↔y" => Operations::SwapXY,
            "sin" => Operations::Sin,
            "asin" => Operations::ASin,
            "cos" => Operations::Cos,
            "acos" => Operations::ACos,
            "tan" => Operations::Tan,
            "atan" => Operations::ATan,
            "√x" => Operations::SquareRoot,
            "yˣ" => Operations::PowerYX,
            "1/x" => Operations::OneOverX,
            "x²" => Operations::Squared,
            "ˣ√y" => Operations::XRootY,
            "eˣ" => Operations::ExpX,
            "LN" => Operations::Ln,
            "LOG" => Operations::Log10,
            "10ˣ" => Operations::Power10X,
            _ => panic!("Operation {} not yet implemented.", value),
        }
    }
}

/// Enum to hold all special key operations.
#[derive(Clone, Debug, PartialEq)]
pub enum SpecialKeys {
    Clear,
    Backspace,
    Enter,
    Pi,
}

impl From<SharedString> for SpecialKeys {
    fn from(value: SharedString) -> Self {
        match value.as_str() {
            "C" => SpecialKeys::Clear,
            "←" => SpecialKeys::Backspace,
            "Enter" => SpecialKeys::Enter,
            "π" => SpecialKeys::Pi,
            _ => panic!("Special key {} not yet implemented.", value),
        }
    }
}

/// Enum to hold the state of the x stack value.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum StackState {
    Fixed,          // The stack is fixed, current value does not matter.
    ReadyOverwrite, // The value is ready to be overwritten
    Typing,         // We are actively writing to it
}

/// Potential display choices - my very personal selection
#[derive(Debug, Default, PartialEq)]
pub enum NumberDisplay {
    #[default]
    Scientific9, // Scientific notation with 9 digits after .
    Number9, // Number with 9 digits after .
    Hex,
    Bin,
}

impl NumberDisplay {
    fn format_number(&self, value: f64) -> String {
        match self {
            NumberDisplay::Scientific9 => format!("{:.9E}", value),
            NumberDisplay::Number9 => format!("{:.9}", value),
            NumberDisplay::Hex => format!("{:x}", value.round() as u64),
            NumberDisplay::Bin => format!("{:b}", value.round() as u64),
        }
    }
}

impl From<SharedString> for NumberDisplay {
    fn from(value: SharedString) -> Self {
        match value.as_str() {
            "num" => Self::Number9,
            "hex" => Self::Hex,
            "bin" => Self::Bin,
            _ => Self::Scientific9,
        }
    }
}

/// Angle mode to decide if we are in degrees or radian.
#[derive(Debug, Default, PartialEq)]
pub enum AngleMode {
    #[default]
    Radian,
    Degree,
}

impl From<SharedString> for AngleMode {
    fn from(value: SharedString) -> Self {
        match value.as_str() {
            "deg" => Self::Degree,
            _ => Self::Radian,
        }
    }
}

impl AngleMode {
    /// Convert a value from the current AngleMode to radian.
    fn convert_to_radian(&self, value: f64) -> f64 {
        match self {
            AngleMode::Radian => value,
            AngleMode::Degree => value.to_radians(),
        }
    }

    /// Convert a value from radians to current AngleMode.
    fn convert_to_wanted(&self, value: f64) -> f64 {
        match self {
            AngleMode::Radian => value,
            AngleMode::Degree => value.to_degrees(),
        }
    }
}

/// Structure to hold the stack of numbers and perform operations on them.
///
/// The x stack can be in different states, see the `StackState` enum for more details.
pub struct Stack {
    stack: Vec<f64>,
    x_state: StackState,
    current_number: CurrentNumber,
    fmt_display: NumberDisplay,
    angle_mode: AngleMode,
}

impl Default for Stack {
    fn default() -> Self {
        Stack {
            stack: vec![0.0; 4],
            x_state: StackState::Fixed,
            current_number: CurrentNumber::default(),
            fmt_display: NumberDisplay::default(),
            angle_mode: AngleMode::default(),
        }
    }
}

impl Stack {
    /// Get the current state of the x stack.
    pub fn get_stack_state(&self) -> StackState {
        self.x_state
    }

    /// Set the angle mode.
    pub fn set_angle_mode(&mut self, value: AngleMode) {
        self.angle_mode = value;
    }

    /// Set the display format.
    pub fn set_fmt_display(&mut self, value: NumberDisplay) {
        self.fmt_display = value;
    }

    /// Press the enter button on a stack and turn the x into overwritable
    pub fn enter(&mut self) {
        match self.x_state {
            StackState::Typing => {
                if let Ok(x) = self.current_number.get_value() {
                    self.stack.push(x);
                }
                self.x_state = StackState::ReadyOverwrite;
            }
            _ => {
                let x = self.stack.last().unwrap_or(&0.0);
                self.stack.push(*x);
                self.x_state = StackState::Fixed;
            }
        }
    }

    /// Type a character into the current number of the stack.
    pub fn type_character(&mut self, c: AllowedCharacters) -> Result<String> {
        match self.x_state {
            StackState::Fixed => {
                self.current_number = CurrentNumber::default();
                self.x_state = StackState::Typing;
            }
            StackState::ReadyOverwrite => {
                self.current_number = CurrentNumber::default();
                self.x_state = StackState::Typing;
            }
            StackState::Typing => (),
        }
        self.current_number.add_character(c)
    }

    /// Perform an operation on the stack.
    pub fn perform_operation(&mut self, op: Operations) -> Result<()> {
        match op {
            Operations::Add => self.perform_operation_x_y(|x, y| y + x)?,
            Operations::Subtract => self.perform_operation_x_y(|x, y| y - x)?,
            Operations::Multiply => self.perform_operation_x_y(|x, y| y * x)?,
            Operations::Divide => self.perform_operation_x_y(|x, y| y / x)?,
            Operations::SwapXY => {
                if self.x_state == StackState::Typing {
                    self.stack.push(self.current_number.get_value()?);
                }
                let x_ind = self.stack.len() - 1;
                if x_ind >= 1 {
                    self.stack.swap(x_ind, x_ind - 1);
                    self.current_number
                        .set_to_value(self.get_stack_entry(0).expect("Stack entry 0 is available"));
                    self.x_state = StackState::Fixed;
                }
            }
            Operations::Sin => self.perform_operation_x_angle_from(f64::sin)?,
            Operations::Cos => self.perform_operation_x_angle_from(f64::cos)?,
            Operations::Tan => self.perform_operation_x_angle_from(f64::tan)?,
            Operations::ASin => self.perform_operation_x_angle_to(f64::asin)?,
            Operations::ACos => self.perform_operation_x_angle_to(f64::acos)?,
            Operations::ATan => self.perform_operation_x_angle_to(f64::atan)?,
            Operations::Squared => self.perform_operation_x(|x| x * x)?,
            Operations::SquareRoot => self.perform_operation_x(f64::sqrt)?,
            Operations::PowerYX => self.perform_operation_x_y(|x, y| y.powf(x))?,
            Operations::XRootY => self.perform_operation_x_y(|x, y| y.powf(1.0 / x))?,
            Operations::Ln => self.perform_operation_x(f64::ln)?,
            Operations::Log10 => self.perform_operation_x(f64::log10)?,
            Operations::ExpX => self.perform_operation_x(f64::exp)?,
            Operations::Power10X => self.perform_operation_x(|x| 10.0_f64.powf(x))?,
            Operations::OneOverX => self.perform_operation_x(|x| 1.0 / x)?,
        }
        Ok(())
    }

    fn perform_operation_x_y(&mut self, op: fn(f64, f64) -> f64) -> Result<()> {
        let x = if self.x_state == StackState::Fixed {
            self.stack.pop().expect("Stack is empty. Cannot pop")
        } else {
            self.current_number.get_value()?
        };
        let y = self
            .stack
            .pop()
            .expect("Stack second pop failed because it is empty.");
        self.stack.push(op(x, y));
        self.x_state = StackState::Fixed;
        Ok(())
    }

    fn perform_operation_x(&mut self, op: fn(f64) -> f64) -> Result<()> {
        let x = if self.x_state == StackState::Fixed {
            self.stack.pop().expect("Stack should not be empty")
        } else {
            self.current_number.get_value()?
        };
        self.stack.push(op(x));
        self.x_state = StackState::Fixed;
        Ok(())
    }

    /// Convert from an angle to radian first for trig functions
    fn perform_operation_x_angle_from(&mut self, op: fn(f64) -> f64) -> Result<()> {
        let x = if self.x_state == StackState::Fixed {
            self.stack.pop().expect("Stack should not be empty")
        } else {
            self.current_number.get_value()?
        };
        let x = self.angle_mode.convert_to_radian(x);
        self.stack.push(op(x));
        self.x_state = StackState::Fixed;
        Ok(())
    }

    /// Convert to an angle from radian after for trig functions
    fn perform_operation_x_angle_to(&mut self, op: fn(f64) -> f64) -> Result<()> {
        let x = if self.x_state == StackState::Fixed {
            self.stack.pop().expect("Stack should not be empty")
        } else {
            self.current_number.get_value()?
        };
        let result = self.angle_mode.convert_to_wanted(op(x));
        self.stack.push(result);
        self.x_state = StackState::Fixed;
        Ok(())
    }

    pub fn special_key(&mut self, sk: SpecialKeys) -> Result<()> {
        match sk {
            SpecialKeys::Enter => self.enter(),
            SpecialKeys::Backspace => self.current_number.remove_one_character(),
            SpecialKeys::Clear => {
                self.current_number.set_to_zero();
                self.x_state = StackState::ReadyOverwrite;
            }
            SpecialKeys::Pi => {
                if self.x_state == StackState::Typing {
                    self.enter()
                };
                self.stack.push(f64::consts::PI);
                self.x_state = StackState::Fixed;
            }
        }
        Ok(())
    }

    /// Get current value as a string to display.
    pub fn get_current_value(&self) -> String {
        let ret = self.current_number.get_formatted_string();
        if let Some(shortened) = fmt_entry_too_long(&ret) {
            shortened
        } else {
            ret
        }
    }

    /// Get a stack entry by its index.
    ///
    /// Returns `None` if the index is out of bounds.
    /// The last value is at index 0.
    pub fn get_stack_entry(&self, index: usize) -> Option<f64> {
        let len = self.stack.len();
        if index < len {
            Some(self.stack[len - index - 1])
        } else {
            None
        }
    }

    /// Get a stack entry as a formatted string.
    /// If we popped too many entries from the stack, we just return 0 (an empty entry)
    pub fn get_stack_entry_fmt(&self, index: usize) -> String {
        let ret = self
            .get_stack_entry(index)
            .map(|val| self.fmt_display.format_number(val))
            .unwrap_or(self.fmt_display.format_number(0.0));
        if let Some(shortened) = fmt_entry_too_long(&ret) {
            shortened
        } else {
            ret
        }
    }
}

/// Format an entry with right arrow first and then remaining digits if it's too long.
///
/// Returns `None` if string is too short.
fn fmt_entry_too_long(entry: &str) -> Option<String> {
    let length = entry.chars().count();
    if length <= MAX_DIGITS {
        None
    } else {
        let mut tmp = String::from("←");
        entry
            .chars()
            .skip(length - MAX_DIGITS + 2)
            .for_each(|c| tmp.push(c));
        Some(tmp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_current_number_default() {
        let stack = Stack::default();
        assert_eq!(stack.get_stack_entry(0).unwrap(), 0.0_f64);
        assert_eq!(stack.get_stack_entry(1).unwrap(), 0.0_f64);
        assert_eq!(stack.get_stack_entry(2).unwrap(), 0.0_f64);
        assert_eq!(stack.get_stack_entry(3).unwrap(), 0.0_f64);

        assert_eq!(stack.get_current_value(), "");
    }

    #[test]
    fn test_current_number_add() {
        let mut stack = Stack::default();
        let _ = stack.type_character("1".into());
        let _ = stack.type_character("2".into());
        let _ = stack.type_character("4".into());
        let _ = stack.special_key(SpecialKeys::Enter);
        assert_eq!(stack.get_stack_entry(0).unwrap(), 124.0_f64);
    }

    #[test]
    fn test_current_number_decimal() {
        // FIXME: Needs to be changed when we allow entering fractions
        let mut stack = Stack::default();
        let _ = stack.type_character("1".into());
        let _ = stack.type_character(".".into());
        let _ = stack.type_character("2".into());
        let err = stack.type_character(".".into());
        assert!(err.is_err());
        let _ = stack.type_character("4".into());
        let _ = stack.special_key(SpecialKeys::Enter);
        assert_eq!(stack.get_stack_entry(0).unwrap(), 1.24_f64);
    }

    #[test]
    fn test_current_number_power_10() {
        let mut stack = Stack::default();
        let _ = stack.type_character("2".into());
        let _ = stack.type_character("E".into());
        let _ = stack.type_character("2".into());
        let err = stack.type_character("E".into());
        assert!(err.is_err());
        let err = stack.type_character(".".into());
        assert!(err.is_err());
        let _ = stack.special_key(SpecialKeys::Enter);
        assert_eq!(stack.get_stack_entry(0).unwrap(), 200_f64);
    }

    #[test]
    fn test_current_number_negative() {
        let mut stack = Stack::default();
        let _ = stack.type_character("1".into());
        let _ = stack.type_character("2".into());
        let _ = stack.type_character(".".into());
        let _ = stack.type_character("+/-".into());
        let _ = stack.type_character("3".into());
        let _ = stack.type_character("+/-".into());
        let _ = stack.type_character("+/-".into());
        let _ = stack.type_character("E".into());
        let _ = stack.type_character("2".into());
        let _ = stack.special_key(SpecialKeys::Enter);
        assert_eq!(stack.get_stack_entry(0).unwrap(), -1230_f64);
    }

    #[test]
    fn test_current_number_exp_negative() {
        let mut stack = Stack::default();
        let _ = stack.type_character("1".into());
        let _ = stack.type_character("E".into());
        let _ = stack.type_character("+/-".into());
        let _ = stack.type_character("2".into());
        let _ = stack.type_character("+/-".into());
        let _ = stack.type_character("+/-".into());
        let _ = stack.special_key(SpecialKeys::Enter);
        assert_eq!(stack.get_stack_entry(0).unwrap(), 0.01_f64);
    }

    #[test]
    fn test_stack_operations_x_y() {
        let mut stack = Stack::default();
        let _ = stack.type_character("1".into());
        let _ = stack.special_key(SpecialKeys::Enter);
        let _ = stack.type_character("2".into());
        let _ = stack.perform_operation(Operations::Add);
        assert_eq!(stack.get_stack_entry(0).unwrap(), 3.0_f64);
    }

    #[test]
    fn test_swap_x_y() {
        let mut stack = Stack::default();
        let _ = stack.type_character("1".into());
        let _ = stack.special_key(SpecialKeys::Enter);
        let _ = stack.type_character("2".into());
        let _ = stack.perform_operation(Operations::SwapXY);
        assert_eq!(stack.get_stack_entry(0).unwrap(), 1.0_f64);
        assert_eq!(stack.get_stack_entry(1).unwrap(), 2.0_f64);
        let _ = stack.perform_operation(Operations::Divide);
        assert_eq!(stack.get_stack_entry(0).unwrap(), 2.0_f64);
    }

    #[test]
    fn test_stack_operations_x() {
        let mut stack = Stack::default();
        let _ = stack.type_character("1".into());
        let _ = stack.perform_operation(Operations::Sin);
        assert_eq!(stack.get_stack_entry(0).unwrap(), 0.8414709848078965_f64);
        let _ = stack.type_character("8".into());
        let _ = stack.type_character("1".into());
        let _ = stack.special_key(SpecialKeys::Enter);
        let _ = stack.type_character("4".into());
        let _ = stack.perform_operation(Operations::XRootY);
        assert_eq!(stack.get_stack_entry(0).unwrap(), 3.0_f64);
    }

    #[test]
    fn test_addition_division() {
        let mut stack = Stack::default();
        let _ = stack.type_character("5".into()); // 5
        let _ = stack.special_key(SpecialKeys::Enter);
        let _ = stack.type_character("5".into());
        let _ = stack.type_character("5".into()); // 55
        let _ = stack.perform_operation(Operations::Add); // 60
        assert_eq!(stack.get_stack_entry(0).unwrap(), 60.0_f64);
        let _ = stack.type_character("1".into());
        let _ = stack.type_character("0".into());
        let _ = stack.perform_operation(Operations::Divide);
        assert_eq!(stack.get_stack_entry(0).unwrap(), 6.0_f64);
    }

    /// Test that when enter is pressed before operation, the current value is not used unless
    /// edited
    #[test]
    fn test_enter_pressed_before_operation() {
        let mut stack = Stack::default();
        let _ = stack.type_character("5".into());
        let _ = stack.special_key(SpecialKeys::Enter);
        let _ = stack.type_character("3".into());
        let _ = stack.special_key(SpecialKeys::Enter);
        let _ = stack.perform_operation(Operations::Add);
        assert_eq!(stack.get_stack_entry(0).unwrap(), 6.0_f64);
    }
}
