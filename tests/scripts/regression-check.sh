#!/usr/bin/env bash

set -eou pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" >/dev/null 2>&1 && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

print_header() {
    echo -e "${GREEN}========================================${NC}"
    echo -e "${GREEN}  bat 输出链路回归检查${NC}"
    echo -e "${GREEN}  Output Chain Regression Test Suite${NC}"
    echo -e "${GREEN}========================================${NC}"
    echo
}

print_usage() {
    cat <<EOF
用法: $0 [选项]

选项:
    --help, -h          显示此帮助信息
    --check-toolchain   仅检查 Rust 工具链是否可用
    --list-tests        列出所有可用的回归测试
    --test <name>       运行指定的单个测试
    --all               运行所有回归测试 (默认)
    --unit              运行单元测试
    --integration       运行集成测试
    --regression        仅运行输出链路回归测试
    --doc               检查文档示例一致性

覆盖的关键约定:
    1. --plain 不被分页或颜色逻辑意外改写
       - -p 单次: 仅设置 Plain 样式，不改变分页行为
       - -pp 双次: 同时禁用分页器
       - --plain + --color=always: 仍保持纯文本输出

    2. --line-range ProcessOnly 行保持语法高亮状态
       - 语义定义:
         * ProcessAndOutput (out_of_range=false): 处理语法高亮 + 输出到终端
         * ProcessOnly (out_of_range=true): 仅处理语法高亮（更新状态），不输出
       - 范围前/后的行被标记为 ProcessOnly，但仍会调用语法高亮器
       - 确保多行字符串、注释等跨越多行的语法结构正确高亮

    3. SimplePrinter/InteractivePrinter 分支行为
       - loop_through=true (管道输出): 使用 SimplePrinter (直通模式)
       - loop_through=false (交互/强制装饰): 使用 InteractivePrinter

    4. --paging=never, -P, --no-paging 行为固定
       - 明确禁用分页器，不被其他选项覆盖

    5. --highlight-line, snip 分隔符行为
       - 高亮行功能正常工作
       - 多范围之间显示 snip 分隔符 (8<)

    6. 文档示例一致性
       - README.md 中的示例与实际行为一致

环境要求:
    - Rust 工具链 (rustc, cargo) 版本 >= 1.88
    - 测试时需要网络连接 (首次构建可能需要下载依赖)

示例:
    $0 --regression          # 运行输出链路回归测试
    $0 --all                 # 运行所有测试
    $0 --doc                 # 检查文档示例
    $0 --check-toolchain     # 检查环境
EOF
}

check_rust_toolchain() {
    echo -e "${YELLOW}检查 Rust 工具链...${NC}"
    
    if ! command -v rustc &> /dev/null; then
        echo -e "${RED}错误: 未找到 rustc 命令${NC}"
        echo -e "${RED}请安装 Rust 工具链: https://www.rust-lang.org/tools/install${NC}"
        echo -e "${YELLOW}快速安装 (Unix-like):${NC}"
        echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
        return 1
    fi
    
    if ! command -v cargo &> /dev/null; then
        echo -e "${RED}错误: 未找到 cargo 命令${NC}"
        echo -e "${RED}请确保 Rust 工具链完整安装${NC}"
        return 1
    fi
    
    local rust_version
    rust_version=$(rustc --version | grep -oP 'rustc \K[0-9]+\.[0-9]+')
    echo -e "${GREEN}✓ 找到 rustc: $(rustc --version)${NC}"
    echo -e "${GREEN}✓ 找到 cargo: $(cargo --version)${NC}"
    
    local major minor
    IFS='.' read -r major minor <<< "$rust_version"
    if (( major < 1 || (major == 1 && minor < 88) )); then
        echo -e "${YELLOW}警告: bat 需要 Rust 1.88+，当前版本为 $rust_version${NC}"
        echo -e "${YELLOW}建议更新: rustup update${NC}"
    else
        echo -e "${GREEN}✓ Rust 版本满足要求 (>= 1.88)${NC}"
    fi
    
    echo
    return 0
}

list_regression_tests() {
    echo -e "${YELLOW}可用的回归测试:${NC}"
    echo
    echo "=== Plain 模式约定 ==="
    echo "  plain_mode_single_p_does_not_disable_paging    - -p 单次不禁用分页"
    echo "  plain_mode_double_p_disables_paging             - -pp 双次禁用分页"
    echo "  plain_mode_second_p_after_paging_disables_it    - -p 在 --paging=always 之后禁用"
    echo "  plain_mode_p_resets_style_to_plain              - -p 重置样式为 plain"
    echo "  plain_mode_plain_not_overridden_by_color_always - --color=always 不覆盖 plain"
    
    echo
    echo "=== 行范围处理约定 ==="
    echo "  line_range_basic_output                          - 基本行范围功能"
    echo "  line_range_with_snip_shows_separator            - 多范围间显示 snip 分隔符"
    echo "  line_range_process_only_lines_still_update_syntax_highlighter_state   - ProcessOnly 行(范围前/后)仍更新语法高亮状态"
    echo "  line_range_context_syntax                        - 上下文语法 (N::C)"
    echo "  line_range_negative_offset_from_end              - 负偏移 (从文件末尾)"
    
    echo
    echo "=== 打印器分支约定 ==="
    echo "  simple_printer_vs_interactive_printer_loop_through   - SimplePrinter (管道模式)"
    echo "  simple_printer_vs_interactive_printer_interactive    - InteractivePrinter (装饰模式)"
    
    echo
    echo "=== 分页器约定 ==="
    echo "  paging_never_explicit                          - --paging=never"
    echo "  paging_never_via_short_flag                    - -P (短标志)"
    echo "  paging_never_via_no_paging                     - --no-paging"
    
    echo
    echo "=== 高亮行为约定 ==="
    echo "  highlight_line_basic                           - 基本高亮行"
    echo "  highlight_line_multiple_ranges                 - 多范围高亮"
    
    echo
    echo "=== ANSI/Plain 输出约定 ==="
    echo "  ansi_output_with_color_always                  - --color=always 输出 ANSI"
    echo "  plain_output_with_color_never                  - --color=never 无 ANSI"
    
    echo
    echo "=== 文档示例一致性 ==="
    echo "  readme_example_*                               - README 示例验证"
    echo
}

run_regression_tests() {
    echo -e "${YELLOW}运行输出链路回归测试...${NC}"
    echo
    
    cd "$PROJECT_ROOT"
    
    local test_args=()
    if [[ $# -gt 0 ]]; then
        test_args=("$@")
    fi
    
    echo -e "${YELLOW}测试覆盖:${NC}"
    echo "  1. --plain 与分页/颜色逻辑的交互"
    echo "  2. --line-range 范围外行的语法高亮状态保持"
    echo "  3. SimplePrinter/InteractivePrinter 分支选择"
    echo "  4. --paging=never/-P/--no-paging 行为"
    echo "  5. --highlight-line 和 snip 分隔符行为"
    echo "  6. ANSI/plain 输出模式"
    echo "  7. README 文档示例一致性"
    echo
    
    if [[ ${#test_args[@]} -gt 0 ]]; then
        echo -e "${YELLOW}运行指定测试: ${test_args[*]}${NC}"
        cargo test --test regression_output_chain "${test_args[@]}" -- --nocapture
    else
        echo -e "${YELLOW}运行所有回归测试...${NC}"
        cargo test --test regression_output_chain -- --nocapture
    fi
    
    local exit_code=$?
    
    echo
    if [[ $exit_code -eq 0 ]]; then
        echo -e "${GREEN}========================================${NC}"
        echo -e "${GREEN}  所有回归测试通过!${NC}"
        echo -e "${GREEN}  All regression tests passed!${NC}"
        echo -e "${GREEN}========================================${NC}"
    else
        echo -e "${RED}========================================${NC}"
        echo -e "${RED}  部分回归测试失败!${NC}"
        echo -e "${RED}  Some regression tests failed!${NC}"
        echo -e "${RED}========================================${NC}"
        echo -e "${YELLOW}可能的原因:${NC}"
        echo "  - 内部重构破坏了原有约定"
        echo "  - CLI 参数解析逻辑发生变化"
        echo "  - 打印器分支选择逻辑改变"
        echo "  - 行范围处理逻辑修改"
        echo
        echo -e "${YELLOW}请检查:${NC}"
        echo "  1. src/bin/bat/app.rs - 参数解析到 Config 的转换"
        echo "  2. src/controller.rs - 打印器选择和行范围处理"
        echo "  3. src/printer.rs - SimplePrinter/InteractivePrinter 实现"
        echo "  4. src/line_range.rs - 行范围检查逻辑"
    fi
    
    return $exit_code
}

run_all_tests() {
    echo -e "${YELLOW}运行所有测试 (单元 + 集成 + 回归)...${NC}"
    echo
    
    cd "$PROJECT_ROOT"
    
    echo -e "${YELLOW}1. 单元测试...${NC}"
    cargo test --lib
    
    echo
    echo -e "${YELLOW}2. 集成测试...${NC}"
    cargo test --test integration_tests
    
    echo
    echo -e "${YELLOW}3. 输出链路回归测试...${NC}"
    cargo test --test regression_output_chain
    
    echo
    echo -e "${GREEN}所有测试运行完成${NC}"
}

run_unit_tests() {
    echo -e "${YELLOW}运行单元测试...${NC}"
    cd "$PROJECT_ROOT"
    cargo test --lib
}

run_integration_tests() {
    echo -e "${YELLOW}运行集成测试...${NC}"
    cd "$PROJECT_ROOT"
    cargo test --test integration_tests
}

check_doc_examples() {
    echo -e "${YELLOW}检查文档示例一致性...${NC}"
    echo
    
    cd "$PROJECT_ROOT"
    
    echo -e "${YELLOW}通过回归测试验证 README 示例...${NC}"
    
    local doc_tests=(
        "readme_example_plain_mode_piping"
        "readme_example_manpager"
        "readme_example_help_alias"
        "readme_example_line_numbers"
        "readme_example_cat_alias_paging_never"
        "readme_example_fzf_preview"
        "readme_example_tail_f"
    )
    
    echo -e "${YELLOW}运行文档示例测试...${NC}"
    for test in "${doc_tests[@]}"; do
        echo "  测试: $test"
    done
    echo
    
    cargo test --test regression_output_chain readme_example -- --nocapture
    
    local exit_code=$?
    
    echo
    if [[ $exit_code -eq 0 ]]; then
        echo -e "${GREEN}✓ 所有文档示例测试通过${NC}"
    else
        echo -e "${RED}✗ 部分文档示例测试失败${NC}"
        echo -e "${YELLOW}请检查 README.md 中的示例是否与实际行为一致${NC}"
    fi
    
    return $exit_code
}

main() {
    print_header
    
    local action="all"
    
    while [[ $# -gt 0 ]]; do
        case $1 in
            --help|-h)
                print_usage
                exit 0
                ;;
            --check-toolchain)
                action="check-toolchain"
                shift
                ;;
            --list-tests)
                action="list-tests"
                shift
                ;;
            --test)
                action="test"
                shift
                TEST_NAME="$1"
                shift
                ;;
            --all)
                action="all"
                shift
                ;;
            --unit)
                action="unit"
                shift
                ;;
            --integration)
                action="integration"
                shift
                ;;
            --regression)
                action="regression"
                shift
                ;;
            --doc)
                action="doc"
                shift
                ;;
            *)
                echo -e "${RED}未知选项: $1${NC}"
                print_usage
                exit 1
                ;;
        esac
    done
    
    case $action in
        check-toolchain)
            check_rust_toolchain
            ;;
        list-tests)
            list_regression_tests
            ;;
        test)
            check_rust_toolchain || exit 1
            run_regression_tests "$TEST_NAME"
            ;;
        all)
            check_rust_toolchain || exit 1
            run_all_tests
            ;;
        unit)
            check_rust_toolchain || exit 1
            run_unit_tests
            ;;
        integration)
            check_rust_toolchain || exit 1
            run_integration_tests
            ;;
        regression)
            check_rust_toolchain || exit 1
            run_regression_tests
            ;;
        doc)
            check_rust_toolchain || exit 1
            check_doc_examples
            ;;
    esac
}

main "$@"
