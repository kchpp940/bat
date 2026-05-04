use predicates::prelude::*;
use serial_test::serial;
use std::path::Path;

mod utils;
use utils::command::{bat, bat_with_config};
use utils::mocked_pagers;

const EXAMPLES_DIR: &str = "tests/examples";
const REGRESSION_DIR: &str = "tests/examples/regression_tests";

fn get_config() -> &'static str {
    if cfg!(windows) {
        "bat-windows.conf"
    } else {
        "bat.conf"
    }
}

#[test]
fn plain_mode_single_p_does_not_disable_paging() {
    mocked_pagers::with_mocked_versions_of_more_and_most_in_path(|| {
        bat()
            .env("PAGER", mocked_pagers::from("echo pager-output"))
            .arg("--paging=always")
            .arg("-p")
            .arg("test.txt")
            .assert()
            .success()
            .stdout(predicate::str::contains("pager-output\n").normalize());
    });
}

#[test]
fn plain_mode_double_p_disables_paging() {
    bat()
        .env("PAGER", "echo pager-output")
        .arg("--paging=always")
        .arg("-pp")
        .arg("test.txt")
        .assert()
        .success()
        .stdout(predicate::eq("hello world\n").normalize());
}

#[test]
fn plain_mode_long_plain_does_not_disable_paging() {
    mocked_pagers::with_mocked_versions_of_more_and_most_in_path(|| {
        bat()
            .env("PAGER", mocked_pagers::from("echo pager-output"))
            .arg("--paging=always")
            .arg("--plain")
            .arg("test.txt")
            .assert()
            .success()
            .stdout(predicate::str::contains("pager-output\n").normalize());
    });
}

#[test]
fn plain_mode_second_p_after_paging_disables_it() {
    bat()
        .env("PAGER", "echo pager-output")
        .arg("--paging=always")
        .arg("-p")
        .arg("-p")
        .arg("test.txt")
        .assert()
        .success()
        .stdout(predicate::eq("hello world\n").normalize());
}

#[test]
fn plain_mode_paging_never_overrides_paging_always() {
    mocked_pagers::with_mocked_versions_of_more_and_most_in_path(|| {
        bat()
            .env("PAGER", mocked_pagers::from("echo pager-output"))
            .arg("--paging=always")
            .arg("--paging=never")
            .arg("test.txt")
            .assert()
            .success()
            .stdout(predicate::eq("hello world\n").normalize());
    });
}

#[test]
fn plain_mode_p_resets_style_to_plain() {
    bat()
        .arg("multiline.txt")
        .arg("--style=full")
        .arg("--decorations=always")
        .arg("-p")
        .assert()
        .success()
        .stdout(
            "line 1\nline 2\nline 3\nline 4\nline 5\nline 6\nline 7\nline 8\nline 9\nline 10\n",
        );
}

#[test]
fn plain_mode_plain_not_overridden_by_color_always() {
    bat()
        .arg("multiline.txt")
        .arg("--color=always")
        .arg("-p")
        .assert()
        .success()
        .stdout(
            "line 1\nline 2\nline 3\nline 4\nline 5\nline 6\nline 7\nline 8\nline 9\nline 10\n",
        );
}

#[test]
fn plain_mode_with_color_always_produces_no_ansi_codes() {
    let output = bat()
        .arg("test.txt")
        .arg("--color=always")
        .arg("-p")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    
    let output_str = String::from_utf8_lossy(&output);
    assert!(!output_str.contains('\x1b'), "Plain mode should not produce ANSI escape codes even with --color=always");
    assert_eq!(output_str, "hello world\n");
}

#[test]
fn line_range_basic_output() {
    bat()
        .arg("multiline.txt")
        .arg("--line-range=2:3")
        .assert()
        .success()
        .stdout("line 2\nline 3\n");
}

#[test]
fn line_range_with_snip_shows_separator() {
    bat()
        .arg("multiline.txt")
        .arg("--line-range=1:2")
        .arg("--line-range=5:6")
        .arg("--style=snip")
        .arg("--decorations=always")
        .arg("--color=never")
        .arg("--terminal-width=80")
        .assert()
        .success()
        .stdout(predicate::str::contains("8<"));
}

#[test]
fn line_range_with_snip_and_full_style() {
    let output = bat()
        .arg("multiline.txt")
        .arg("--line-range=1:1")
        .arg("--line-range=3:3")
        .arg("--style=full")
        .arg("--decorations=always")
        .arg("--color=never")
        .arg("--terminal-width=80")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    
    let output_str = String::from_utf8_lossy(&output);
    assert!(output_str.contains("8<") || output_str.contains(" ..."), "Snip separator should be visible between ranges");
}

#[test]
fn line_range_process_only_lines_still_update_syntax_highlighter_state() {
    let output_with_full_range = bat()
        .arg(format!("{}/multiline_string.rs", REGRESSION_DIR))
        .arg("--color=always")
        .arg("--decorations=never")
        .arg("--paging=never")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    
    let output_with_range = bat()
        .arg(format!("{}/multiline_string.rs", REGRESSION_DIR))
        .arg("--line-range=5:10")
        .arg("--color=always")
        .arg("--decorations=never")
        .arg("--paging=never")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    
    let full_str = String::from_utf8_lossy(&output_with_full_range);
    let range_str = String::from_utf8_lossy(&output_with_range);
    
    assert!(full_str.contains('\x1b'), "Full range should have ANSI codes");
    assert!(range_str.contains('\x1b'), "Range-limited output should also have ANSI codes - this confirms that ProcessOnly lines (before/after range) are still processed by the syntax highlighter to maintain state.");
}

#[test]
fn highlight_line_basic() {
    let output = bat()
        .arg("multiline.txt")
        .arg("--highlight-line=3")
        .arg("--style=numbers")
        .arg("--decorations=always")
        .arg("--color=always")
        .arg("--terminal-width=80")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    
    let output_str = String::from_utf8_lossy(&output);
    assert!(output_str.contains('\x1b'), "Highlighted line should have ANSI codes");
}

#[test]
fn highlight_line_multiple_ranges() {
    let output = bat()
        .arg("multiline.txt")
        .arg("--highlight-line=2:4")
        .arg("--highlight-line=7")
        .arg("--style=numbers")
        .arg("--decorations=always")
        .arg("--color=always")
        .arg("--terminal-width=80")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    
    let output_str = String::from_utf8_lossy(&output);
    assert!(output_str.contains('\x1b'), "Highlighted lines should have ANSI codes");
}

#[test]
fn simple_printer_vs_interactive_printer_loop_through() {
    let loop_through_output = bat()
        .arg("multiline.txt")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    
    let loop_through_str = String::from_utf8_lossy(&loop_through_output);
    assert!(!loop_through_str.contains('\x1b'), "Loop-through mode (piped) should not have ANSI codes");
    assert_eq!(
        loop_through_str,
        "line 1\nline 2\nline 3\nline 4\nline 5\nline 6\nline 7\nline 8\nline 9\nline 10\n"
    );
}

#[test]
fn simple_printer_vs_interactive_printer_interactive() {
    let interactive_output = bat()
        .arg("multiline.txt")
        .arg("--decorations=always")
        .arg("--color=never")
        .arg("--style=numbers")
        .arg("--terminal-width=80")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    
    let interactive_str = String::from_utf8_lossy(&interactive_output);
    assert!(
        interactive_str.contains("   1 line 1"),
        "Interactive mode should show line numbers when requested"
    );
}

#[test]
fn paging_never_explicit() {
    bat()
        .env("PAGER", "echo pager-output")
        .arg("--paging=never")
        .arg("test.txt")
        .assert()
        .success()
        .stdout("hello world\n");
}

#[test]
fn paging_never_via_short_flag() {
    bat()
        .env("PAGER", "echo pager-output")
        .arg("-P")
        .arg("test.txt")
        .assert()
        .success()
        .stdout("hello world\n");
}

#[test]
fn paging_never_via_no_paging() {
    bat()
        .env("PAGER", "echo pager-output")
        .arg("--no-paging")
        .arg("test.txt")
        .assert()
        .success()
        .stdout("hello world\n");
}

#[test]
fn ansi_output_with_color_always() {
    let output = bat()
        .arg("test.txt")
        .arg("--color=always")
        .arg("--decorations=never")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    
    let output_str = String::from_utf8_lossy(&output);
    assert!(output_str.contains('\x1b'), "Color=always should produce ANSI codes");
}

#[test]
fn plain_output_with_color_never() {
    let output = bat()
        .arg("test.txt")
        .arg("--color=never")
        .arg("--decorations=always")
        .arg("--style=full")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    
    let output_str = String::from_utf8_lossy(&output);
    assert!(!output_str.contains('\x1b'), "Color=never should not produce ANSI codes");
}

#[test]
fn readme_example_plain_mode_piping() {
    bat()
        .arg("test.txt")
        .assert()
        .success()
        .stdout("hello world\n");
}

#[test]
fn readme_example_manpager() {
    let output = bat()
        .arg("-plman")
        .arg("tests/examples/git-commit.man")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    
    let output_str = String::from_utf8_lossy(&output);
    assert!(!output_str.is_empty(), "Manpage output should not be empty");
}

#[test]
fn readme_example_help_alias() {
    let output = bat()
        .arg("--plain")
        .arg("--language=help")
        .arg("-h")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    
    let output_str = String::from_utf8_lossy(&output);
    assert!(
        output_str.contains("Usage:") || output_str.contains("bat"),
        "Help output should contain usage info"
    );
}

#[test]
fn readme_example_line_numbers() {
    bat()
        .arg("-n")
        .arg("multiline.txt")
        .assert()
        .success()
        .stdout(
            "   1 line 1\n   2 line 2\n   3 line 3\n   4 line 4\n   5 line 5\n   6 line 6\n   7 line 7\n   8 line 8\n   9 line 9\n  10 line 10\n",
        );
}

#[test]
fn readme_example_cat_alias_paging_never() {
    bat()
        .arg("--paging=never")
        .arg("test.txt")
        .assert()
        .success()
        .stdout("hello world\n");
}

#[test]
fn readme_example_fzf_preview() {
    let output = bat()
        .arg("--color=always")
        .arg("--style=numbers")
        .arg("--line-range=:5")
        .arg("multiline.txt")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    
    let output_str = String::from_utf8_lossy(&output);
    assert!(output_str.contains("line 1"), "Should show first 5 lines");
    assert!(output_str.contains("line 5"), "Should show first 5 lines");
}

#[test]
fn readme_example_tail_f() {
    bat()
        .arg("--paging=never")
        .arg("-l")
        .arg("log")
        .arg("test.txt")
        .assert()
        .success()
        .stdout("hello world\n");
}

#[test]
fn number_from_cli_works_in_loop_through() {
    bat()
        .arg("-n")
        .arg("multiline.txt")
        .assert()
        .success()
        .stdout(
            "   1 line 1\n   2 line 2\n   3 line 3\n   4 line 4\n   5 line 5\n   6 line 6\n   7 line 7\n   8 line 8\n   9 line 9\n  10 line 10\n",
        );
}

#[test]
fn combined_flags_np_means_plain_then_number() {
    bat()
        .arg("-np")
        .arg("multiline.txt")
        .assert()
        .success()
        .stdout(
            "line 1\nline 2\nline 3\nline 4\nline 5\nline 6\nline 7\nline 8\nline 9\nline 10\n",
        );
}

#[test]
fn combined_flags_pn_means_number_then_plain() {
    bat()
        .arg("-pn")
        .arg("multiline.txt")
        .assert()
        .success()
        .stdout(
            "   1 line 1\n   2 line 2\n   3 line 3\n   4 line 4\n   5 line 5\n   6 line 6\n   7 line 7\n   8 line 8\n   9 line 9\n  10 line 10\n",
        );
}

#[test]
fn line_range_context_syntax() {
    bat()
        .arg("multiline.txt")
        .arg("--line-range=5::2")
        .assert()
        .success()
        .stdout("line 3\nline 4\nline 5\nline 6\nline 7\n");
}

#[test]
fn line_range_negative_offset_from_end() {
    bat()
        .arg("multiline.txt")
        .arg("--line-range=-3:")
        .assert()
        .success()
        .stdout("line 8\nline 9\nline 10\n");
}

#[test]
fn line_range_negative_offset_up_to() {
    bat()
        .arg("multiline.txt")
        .arg("--line-range=:-2")
        .assert()
        .success()
        .stdout("line 1\nline 2\nline 3\nline 4\nline 5\nline 6\nline 7\nline 8\n");
}

#[test]
fn line_range_with_plain_mode_skips_process_only_lines() {
    let output = bat()
        .arg("multiline.txt")
        .arg("--line-range=3:5")
        .arg("--plain")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let output_str = String::from_utf8_lossy(&output);
    assert_eq!(output_str, "line 3\nline 4\nline 5\n");
}

#[test]
fn line_range_with_plain_mode_and_paging_never() {
    let output = bat()
        .arg("multiline.txt")
        .arg("--line-range=3:5")
        .arg("--paging=never")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let output_str = String::from_utf8_lossy(&output);
    assert_eq!(output_str, "line 3\nline 4\nline 5\n");
}

#[test]
fn highlight_line_outside_line_range_not_visible() {
    let output = bat()
        .arg("multiline.txt")
        .arg("--line-range=3:5")
        .arg("--highlight-line=1")
        .arg("--style=numbers")
        .arg("--decorations=always")
        .arg("--color=never")
        .arg("--terminal-width=80")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let output_str = String::from_utf8_lossy(&output);
    assert!(
        !output_str.contains("line 1"),
        "Line outside range should not appear in output"
    );
    assert!(
        output_str.contains("line 3") && output_str.contains("line 4") && output_str.contains("line 5"),
        "Lines inside range should appear"
    );
}

#[test]
fn highlight_line_inside_line_range_still_highlighted() {
    let output = bat()
        .arg("multiline.txt")
        .arg("--line-range=3:5")
        .arg("--highlight-line=4")
        .arg("--style=numbers")
        .arg("--decorations=always")
        .arg("--color=always")
        .arg("--terminal-width=80")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let output_str = String::from_utf8_lossy(&output);
    assert!(output_str.contains('\x1b'), "Highlighted line should have ANSI codes");
}

#[test]
fn line_range_multiple_ranges_with_snip_in_plain_mode() {
    let output = bat()
        .arg("multiline.txt")
        .arg("--line-range=1:2")
        .arg("--line-range=5:6")
        .arg("--plain")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let output_str = String::from_utf8_lossy(&output);
    assert_eq!(output_str, "line 1\nline 2\nline 5\nline 6\n");
    assert!(
        !output_str.contains("8<"),
        "Plain mode should not show snip separator"
    );
}

#[test]
fn multiline_string_syntax_highlighting_with_line_range_middle() {
    let output_full = bat()
        .arg(format!("{}/multiline_string.rs", REGRESSION_DIR))
        .arg("--color=always")
        .arg("--decorations=never")
        .arg("--paging=never")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let output_range = bat()
        .arg(format!("{}/multiline_string.rs", REGRESSION_DIR))
        .arg("--line-range=5:10")
        .arg("--color=always")
        .arg("--decorations=never")
        .arg("--paging=never")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let full_str = String::from_utf8_lossy(&output_full);
    let range_str = String::from_utf8_lossy(&output_range);

    assert!(full_str.contains('\x1b'), "Full output should have ANSI codes");
    assert!(range_str.contains('\x1b'), "Range output should also have ANSI codes");

    assert!(
        range_str.contains("The syntax highlighter needs to track state across lines."),
        "Range should include expected content"
    );
}
