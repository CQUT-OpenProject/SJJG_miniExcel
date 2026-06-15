//! mini-excel —— 基于 Ratatui 的 TUI 迷你 Excel 应用。
//!
//! 按两次 Ctrl+Q 退出。

mod app;
mod clipboard;
mod exit;
mod model;
mod screen;
mod theme;
mod widget;

fn keyboard_enhancement_flags() -> crossterm::event::KeyboardEnhancementFlags {
    crossterm::event::KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
}

fn enable_keyboard_enhancement() -> bool {
    crossterm::execute!(
        std::io::stdout(),
        crossterm::event::PushKeyboardEnhancementFlags(keyboard_enhancement_flags())
    )
    .is_ok()
}

struct TerminalInputGuard {
    keyboard_enhancement_enabled: bool,
    mouse_capture_enabled: bool,
}

impl TerminalInputGuard {
    fn enter() -> std::io::Result<Self> {
        let mut guard = Self {
            keyboard_enhancement_enabled: enable_keyboard_enhancement(),
            mouse_capture_enabled: false,
        };

        crossterm::execute!(std::io::stdout(), crossterm::event::EnableMouseCapture)?;
        guard.mouse_capture_enabled = true;

        Ok(guard)
    }

    fn leave(mut self) -> std::io::Result<()> {
        let mouse_cleanup = self.disable_mouse_capture();
        let keyboard_cleanup = self.disable_keyboard_enhancement();

        mouse_cleanup.and(keyboard_cleanup)
    }

    fn disable_mouse_capture(&mut self) -> std::io::Result<()> {
        if !self.mouse_capture_enabled {
            return Ok(());
        }

        self.mouse_capture_enabled = false;
        crossterm::execute!(std::io::stdout(), crossterm::event::DisableMouseCapture)
    }

    fn disable_keyboard_enhancement(&mut self) -> std::io::Result<()> {
        if !self.keyboard_enhancement_enabled {
            return Ok(());
        }

        self.keyboard_enhancement_enabled = false;
        crossterm::execute!(
            std::io::stdout(),
            crossterm::event::PopKeyboardEnhancementFlags
        )
    }
}

impl Drop for TerminalInputGuard {
    fn drop(&mut self) {
        let _ = self.disable_mouse_capture();
        let _ = self.disable_keyboard_enhancement();
    }
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let initial_file = std::env::args().nth(1);
    let mut app = app::App::new(initial_file);
    ratatui::run(|terminal| {
        let terminal_input = TerminalInputGuard::enter()?;
        let result = app.run(terminal);

        result.and(terminal_input.leave())
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn keyboard_enhancement_disambiguates_modified_enter() {
        assert!(
            super::keyboard_enhancement_flags()
                .contains(crossterm::event::KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
        );
    }
}
