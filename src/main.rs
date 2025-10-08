mod calculator;

use std::{cell::RefCell, error::Error, rc::Rc};

use calculator::*;
use slint::Weak;

slint::include_modules!();

/// Maximum number of digits that fit on the display
pub const MAX_DIGITS: usize = 24;

fn main() -> Result<(), Box<dyn Error>> {
    let ui = AppWindow::new()?;
    let _calc = Calculator::new(ui.as_weak());
    ui.show()?;
    ui.run()?;
    Ok(())
}

struct Calculator {
    ui: Weak<AppWindow>,
    stack: Rc<RefCell<Stack>>,
    display: Rc<Display>,
    clipboard: Rc<RefCell<arboard::Clipboard>>,
}

impl Calculator {
    fn new(ui: Weak<AppWindow>) -> Self {
        let stack = Rc::new(RefCell::new(Stack::default()));
        let display = Rc::new(Display::new(ui.clone(), stack.clone()));
        display.update_from_stack();
        let mut c = Self {
            ui,
            stack,
            display,
            clipboard: Rc::new(RefCell::new(
                arboard::Clipboard::new().expect("Clipboard should be available"),
            )),
        };
        c.init();
        c
    }

    fn init(&mut self) {
        self.on_special_button();
        self.on_operation();
        self.on_number_edit();
        self.on_angle_mode();
        self.on_display_format();
        self.on_yank_to_clipboard();
    }

    fn on_operation(&mut self) {
        let stack = Rc::clone(&self.stack);
        let display = self.display.clone();
        self.ui.unwrap().global::<Logic>().on_operation(move |op| {
            if stack.borrow_mut().perform_operation(op.into()).is_ok() {
                display.update_from_stack();
            }
        });
    }

    fn on_number_edit(&mut self) {
        let stack = Rc::clone(&self.stack);
        let display = self.display.clone();
        self.ui.unwrap().global::<Logic>().on_number_edit(move |c| {
            if stack.borrow_mut().type_character(c.as_str().into()).is_ok() {
                display.update_from_stack_curr_value();
            }
        });
    }

    fn on_special_button(&mut self) {
        let stack = Rc::clone(&self.stack);
        let display = self.display.clone();
        self.ui
            .unwrap()
            .global::<Logic>()
            .on_special_button(move |val| {
                if stack.borrow_mut().special_key(val.clone().into()).is_ok() {
                    let stack_state = stack.borrow().get_stack_state();
                    match stack_state {
                        StackState::Fixed => {
                            display.update_from_stack();
                        }
                        StackState::Typing => {
                            display.update_from_stack_curr_value();
                        }
                        StackState::ReadyOverwrite => {
                            display.update_from_stack_curr_value();
                        }
                    }
                }
            });
    }

    fn on_angle_mode(&mut self) {
        let stack = Rc::clone(&self.stack);
        self.ui
            .unwrap()
            .global::<Logic>()
            .on_angle_mode(move |val| {
                stack.borrow_mut().set_angle_mode(val.into());
            });
    }

    fn on_display_format(&mut self) {
        let stack = Rc::clone(&self.stack);
        let display = self.display.clone();
        self.ui
            .unwrap()
            .global::<Logic>()
            .on_display_format(move |val| {
                stack.borrow_mut().set_fmt_display(val.into());
                if stack.borrow().get_stack_state() == StackState::Typing {
                    display.update_from_stack_curr_value();
                } else {
                    display.update_from_stack();
                }
            });
    }

    fn on_yank_to_clipboard(&mut self) {
        let clipboard = Rc::clone(&self.clipboard);
        self.ui
            .unwrap()
            .global::<Logic>()
            .on_yank_to_clipboard(move |txt| {
                if let Err(e) = clipboard.borrow_mut().set_text(txt.as_str()) {
                    eprintln!("Failed to set clipboard text: {e}");
                }
            });
    }
}

/// struct to update the display
struct Display {
    ui: Weak<AppWindow>,
    stack: Rc<RefCell<Stack>>,
}

impl Display {
    fn new(ui: Weak<AppWindow>, stack: Rc<RefCell<Stack>>) -> Self {
        Self { ui, stack }
    }

    fn update_from_stack(&self) {
        let ui = self.ui.unwrap();
        {
            let stack = self.stack.borrow();
            ui.global::<Logic>()
                .set_current_value(stack.get_stack_entry_fmt(0).into());
            ui.global::<Logic>()
                .set_stack_bottom(stack.get_stack_entry_fmt(1).into());
            ui.global::<Logic>()
                .set_stack_middle(stack.get_stack_entry_fmt(2).into());
            ui.global::<Logic>()
                .set_stack_top(stack.get_stack_entry_fmt(3).into());
        }
    }

    fn update_from_stack_curr_value(&self) {
        let ui = self.ui.unwrap();
        {
            let stack = self.stack.borrow();
            ui.global::<Logic>()
                .set_current_value(stack.get_current_value().into());
            ui.global::<Logic>()
                .set_stack_bottom(stack.get_stack_entry_fmt(0).into());
            ui.global::<Logic>()
                .set_stack_middle(stack.get_stack_entry_fmt(1).into());
            ui.global::<Logic>()
                .set_stack_top(stack.get_stack_entry_fmt(2).into());
        }
    }
}
