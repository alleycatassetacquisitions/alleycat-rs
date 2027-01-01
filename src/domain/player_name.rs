use super::validate_display_name;

#[derive(Debug)]
pub struct PlayerName(String);

impl PlayerName {
    pub fn parse(name: impl AsRef<str>) -> Result<PlayerName, String> {
        let name = validate_display_name(name.as_ref())?;
        Ok(Self(name.to_owned()))
    }
}

impl AsRef<str> for PlayerName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
