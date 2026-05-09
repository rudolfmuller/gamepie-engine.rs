// *key names from winit
#[derive(Debug)]
pub enum Key {
    Character(char),
    /// The `Alt` (Alternative) key.
    ///
    /// This key enables the alternate modifier function for interpreting concurrent or subsequent
    /// keyboard input. This key value is also used for the Apple <kbd>Option</kbd> key.
    Alt,
    /// The Alternate Graphics (<kbd>AltGr</kbd> or <kbd>AltGraph</kbd>) key.
    ///
    /// This key is used enable the ISO Level 3 shift modifier (the standard `Shift` key is the
    /// level 2 modifier).
    AltGraph,
    /// The `Control` or `Ctrl` key.
    ///
    /// Used to enable control modifier function for interpreting concurrent or subsequent keyboard
    /// input.
    Control,
    /// Toggle between scrolling and cursor movement modes.
    ScrollLock,
    /// Used to enable shift modifier function for interpreting concurrent or subsequent keyboard
    /// input.
    Shift,
    // Legacy modifier key. Also called "Super" in certain places.
    Meta,
    // Legacy modifier key.
    Hyper,
    /// Used to enable "super" modifier function for interpreting concurrent or subsequent keyboard
    /// input. This key value is used for the "Windows Logo" key and the Apple `Command` or `⌘`
    /// key.
    ///
    /// Note: In some contexts (e.g. the Web) this is referred to as the "Meta" key.
    Super,
    /// The `Enter` or `↵` key. Used to activate current selection or accept current input. This
    /// key value is also used for the `Return` (Macintosh numpad) key. This key value is also
    /// used for the Android `KEYCODE_DPAD_CENTER`.
    Enter,
    /// The Horizontal Tabulation `Tab` key.
    Tab,
    /// Used in text to insert a space between words. Usually located below the character keys.
    Space,
    /// Navigate or traverse downward. (`KEYCODE_DPAD_DOWN`)
    ArrowDown,
    /// Navigate or traverse leftward. (`KEYCODE_DPAD_LEFT`)
    ArrowLeft,
    /// Navigate or traverse rightward. (`KEYCODE_DPAD_RIGHT`)
    ArrowRight,
    /// Navigate or traverse upward. (`KEYCODE_DPAD_UP`)
    ArrowUp,
    /// The End key, used with keyboard entry to go to the end of content (`KEYCODE_MOVE_END`).
    End,
    /// The Home key, used with keyboard entry, to go to start of content (`KEYCODE_MOVE_HOME`).
    /// For the mobile phone `Home` key (which goes to the phone’s main screen), use [`GoHome`].
    ///
    /// [`GoHome`]: Self::GoHome
    Home,
    /// Scroll down or display next page of content.
    PageDown,
    /// Scroll up or display previous page of content.
    PageUp,
    /// Used to remove the character to the left of the cursor. This key value is also used for
    /// the key labeled `Delete` on MacOS keyboards.
    Backspace,
    /// Remove the currently selected input.
    Clear,
    /// Copy the current selection. (`APPCOMMAND_COPY`)
    Copy,
    /// Cut the current selection. (`APPCOMMAND_CUT`)
    Cut,
    /// Used to delete the character to the right of the cursor. This key value is also used for
    /// the key labeled `Delete` on MacOS keyboards when `Fn` is active.
    Delete,
    /// Toggle between text modes for insertion or overtyping.
    /// (`KEYCODE_INSERT`)
    Insert,
    /// The Paste key. (`APPCOMMAND_PASTE`)
    Paste,
    /// Redo the last action. (`APPCOMMAND_REDO`)
    Redo,
    /// Undo the last action. (`APPCOMMAND_UNDO`)
    Undo,
    /// The `Esc` key. This key was originally used to initiate an escape sequence, but is
    /// now more generally used to exit or "escape" the current context, such as closing a dialog
    /// or exiting full screen mode.
    Escape,
    /// General-purpose function key.
    /// Usually found at the top of the keyboard.
    F1,
    /// General-purpose function key.
    /// Usually found at the top of the keyboard.
    F2,
    /// General-purpose function key.
    /// Usually found at the top of the keyboard.
    F3,
    /// General-purpose function key.
    /// Usually found at the top of the keyboard.
    F4,
    /// General-purpose function key.
    /// Usually found at the top of the keyboard.
    F5,
    /// General-purpose function key.
    /// Usually found at the top of the keyboard.
    F6,
    /// General-purpose function key.
    /// Usually found at the top of the keyboard.
    F7,
    /// General-purpose function key.
    /// Usually found at the top of the keyboard.
    F8,
    /// General-purpose function key.
    /// Usually found at the top of the keyboard.
    F9,
    /// General-purpose function key.
    /// Usually found at the top of the keyboard.
    F10,
    /// General-purpose function key.
    /// Usually found at the top of the keyboard.
    F11,
    /// General-purpose function key.
    /// Usually found at the top of the keyboard.
    F12,
}
impl Key {
    pub(crate) fn from_winit(named: &winit::keyboard::NamedKey) -> Option<Key> {
        match named {
            winit::keyboard::NamedKey::Alt => Some(Key::Alt),
            winit::keyboard::NamedKey::AltGraph => Some(Key::AltGraph),
            winit::keyboard::NamedKey::Control => Some(Key::Control),
            winit::keyboard::NamedKey::ScrollLock => Some(Key::ScrollLock),
            winit::keyboard::NamedKey::Shift => Some(Key::Shift),
            winit::keyboard::NamedKey::Meta => Some(Key::Meta),
            winit::keyboard::NamedKey::Hyper => Some(Key::Hyper),
            winit::keyboard::NamedKey::Super => Some(Key::Super),
            winit::keyboard::NamedKey::Enter => Some(Key::Enter),
            winit::keyboard::NamedKey::Tab => Some(Key::Tab),
            winit::keyboard::NamedKey::Space => Some(Key::Space),
            winit::keyboard::NamedKey::ArrowDown => Some(Key::ArrowDown),
            winit::keyboard::NamedKey::ArrowLeft => Some(Key::ArrowLeft),
            winit::keyboard::NamedKey::ArrowRight => Some(Key::ArrowRight),
            winit::keyboard::NamedKey::ArrowUp => Some(Key::ArrowUp),
            winit::keyboard::NamedKey::End => Some(Key::End),
            winit::keyboard::NamedKey::Home => Some(Key::Home),
            winit::keyboard::NamedKey::PageDown => Some(Key::PageDown),
            winit::keyboard::NamedKey::PageUp => Some(Key::PageUp),
            winit::keyboard::NamedKey::Backspace => Some(Key::Backspace),
            winit::keyboard::NamedKey::Clear => Some(Key::Clear),
            winit::keyboard::NamedKey::Copy => Some(Key::Copy),
            winit::keyboard::NamedKey::Cut => Some(Key::Cut),
            winit::keyboard::NamedKey::Delete => Some(Key::Delete),
            winit::keyboard::NamedKey::Insert => Some(Key::Insert),
            winit::keyboard::NamedKey::Paste => Some(Key::Paste),
            winit::keyboard::NamedKey::Redo => Some(Key::Redo),
            winit::keyboard::NamedKey::Undo => Some(Key::Undo),
            winit::keyboard::NamedKey::Escape => Some(Key::Escape),
            winit::keyboard::NamedKey::F1 => Some(Key::F1),
            winit::keyboard::NamedKey::F2 => Some(Key::F2),
            winit::keyboard::NamedKey::F3 => Some(Key::F3),
            winit::keyboard::NamedKey::F4 => Some(Key::F4),
            winit::keyboard::NamedKey::F5 => Some(Key::F5),
            winit::keyboard::NamedKey::F6 => Some(Key::F6),
            winit::keyboard::NamedKey::F7 => Some(Key::F7),
            winit::keyboard::NamedKey::F8 => Some(Key::F8),
            winit::keyboard::NamedKey::F9 => Some(Key::F9),
            winit::keyboard::NamedKey::F10 => Some(Key::F10),
            winit::keyboard::NamedKey::F11 => Some(Key::F11),
            winit::keyboard::NamedKey::F12 => Some(Key::F12),
            _ => None,
        }
    }
}
