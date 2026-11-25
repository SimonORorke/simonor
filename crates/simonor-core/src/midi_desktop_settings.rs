use crate::{DesktopSettings};

pub trait MidiDesktopSettings : DesktopSettings {
    fn midi_input_device(&self) -> &str;
    fn set_midi_input_device(&mut self, value: &str);
    fn midi_output_device(&self) -> &str;
    fn set_midi_output_device(&mut self, value: &str);
}
