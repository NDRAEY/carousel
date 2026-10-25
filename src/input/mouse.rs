use raylib::ffi::MouseButton as RaylibMouseButton;

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Side,
    Extra,
    Forward,
    Back,
}

impl From<MouseButton> for RaylibMouseButton {
    fn from(value: MouseButton) -> Self {
        match value {
            MouseButton::Left => Self::MOUSE_BUTTON_LEFT,
            MouseButton::Right => Self::MOUSE_BUTTON_RIGHT,
            MouseButton::Middle => Self::MOUSE_BUTTON_MIDDLE,
            MouseButton::Side => Self::MOUSE_BUTTON_SIDE,
            MouseButton::Extra => Self::MOUSE_BUTTON_EXTRA,
            MouseButton::Forward => Self::MOUSE_BUTTON_FORWARD,
            MouseButton::Back => Self::MOUSE_BUTTON_BACK,
        }
    }
}