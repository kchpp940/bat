fn main() {
    let s = r#"
This is a multi-line string.
It spans multiple lines.
The syntax highlighter needs to track state across lines.
"#;

    let json = r#"{
    "key": "value",
    "nested": {
        "inner": true
    }
}"#;

    println!("Multi-line strings test");
}
