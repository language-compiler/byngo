pub struct StringScanner;

impl StringScanner {
    pub fn can_scan(ch: char) -> bool {
        ch == '"'
    }
}
