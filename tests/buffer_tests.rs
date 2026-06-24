use std::io::Write;
use tempfile::NamedTempFile;

// Pull in the editor module from the crate
use kitty::editor::Buffer;

#[test]
fn test_new_buffer_has_one_empty_line() {
    let buf = Buffer::new();
    assert_eq!(buf.line_count(), 1);
    assert_eq!(buf.line(0), "");
}

#[test]
fn test_insert_char() {
    let mut buf = Buffer::new();
    buf.insert_char(0, 0, 'a');
    assert_eq!(buf.line(0), "a");
    buf.insert_char(0, 1, 'b');
    assert_eq!(buf.line(0), "ab");
    buf.insert_char(0, 0, 'z');
    assert_eq!(buf.line(0), "zab");
}

#[test]
fn test_delete_char() {
    let mut buf = Buffer::new();
    buf.insert_char(0, 0, 'a');
    buf.insert_char(0, 1, 'b');
    buf.delete_char(0, 2);
    assert_eq!(buf.line(0), "a");
    buf.delete_char(0, 1);
    assert_eq!(buf.line(0), "");
}

#[test]
fn test_insert_newline() {
    let mut buf = Buffer::new();
    buf.insert_char(0, 0, 'a');
    buf.insert_char(0, 1, 'b');
    buf.insert_newline(0, 1);
    assert_eq!(buf.line_count(), 2);
    assert_eq!(buf.line(0), "a");
    assert_eq!(buf.line(1), "b");
}

#[test]
fn test_delete_line_break() {
    let mut buf = Buffer::new();
    buf.insert_char(0, 0, 'a');
    buf.insert_newline(0, 1);
    buf.insert_char(1, 0, 'b');
    let col = buf.delete_line_break(1);
    assert_eq!(buf.line_count(), 1);
    assert_eq!(buf.line(0), "ab");
    assert_eq!(col, 1);
}

#[test]
fn test_utf8_insert() {
    let mut buf = Buffer::new();
    buf.insert_char(0, 0, '🐱');
    buf.insert_char(0, 1, 'x');
    assert_eq!(buf.line(0), "🐱x");
    assert_eq!(buf.line_len(0), 2);
}

#[test]
fn test_load_save() {
    let mut tmp = NamedTempFile::new().unwrap();
    writeln!(tmp, "hello").unwrap();
    writeln!(tmp, "world").unwrap();

    let path = tmp.path();
    let mut buf = Buffer::from_file(path).unwrap();
    assert_eq!(buf.line(0), "hello");
    assert_eq!(buf.line(1), "world");

    buf.insert_char(0, 5, '!');
    buf.save().unwrap();

    let content = std::fs::read_to_string(path).unwrap();
    assert!(content.starts_with("hello!"));
    assert!(!buf.modified);
}
