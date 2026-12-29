use pitterpat_core::cursor::Cursor;
use std::io;

pub const SUPPORTED: bool = false;

pub fn put_on(_: Cursor) -> io::Result<()> {
    Ok(())
}

pub fn take_off() -> io::Result<()> {
    Ok(())
}

pub fn forget() -> io::Result<()> {
    Ok(())
}

pub fn recover(_: Option<Cursor>) -> io::Result<()> {
    forget()
}

pub fn hold(cursor: Option<Cursor>) {
    if let Some(cursor) = cursor {
        let _ = put_on(cursor);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_never_changes_the_system_cursor() {
        assert!(put_on(Cursor::parse("dot.sky").unwrap()).is_ok());
        assert!(take_off().is_ok());
        assert!(forget().is_ok());
        assert!(recover(None).is_ok());
        hold(Cursor::parse("dot.sky").ok());
    }
}
