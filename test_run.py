"""Smoke-test the installed runners: python3 test_run.py."""
from pathlib import Path
import subprocess
import tempfile

runner = Path(__file__).with_name("run").resolve()
example = runner.parent / "sliding-window/3-LongestSubstringWithoutRepeatingCharacters.kt"
result = subprocess.run(
    [str(runner), str(example)],
    text=True, capture_output=True,
)
assert result.returncode == 0, result.stderr
assert "4 passed, 0 failed, 0 TODO" in result.stdout, result.stdout
print("PASS Kotlin exercise compiles and runs with shared test helpers")
sources = {
    "Example.kt": 'fun main(args: Array<String>) { println(args[0] + readln()) }',
    "Example.kts": 'println(args[0] + readln())',
    "Example.java": 'class Example { public static void main(String[] args) { System.out.println(args[0] + new java.util.Scanner(System.in).nextLine()); } }',
    "example.py": 'import sys; print(sys.argv[1] + input())',
    "example.cpp": '#include <iostream>\n#include <string>\nint main(int, char** argv) { std::string s; std::getline(std::cin, s); std::cout << argv[1] << s << "\\n"; }',
}

with tempfile.TemporaryDirectory(prefix="practice runner ") as directory:
    root = Path(directory)
    for name, source in sources.items():
        path = root / name
        path.write_text(source)
        result = subprocess.run([str(runner), str(path), "hello "], input="world\n", text=True, capture_output=True)
        assert result.returncode == 0, result.stderr
        assert result.stdout == "hello world\n", result.stdout
        print(f"PASS {path.suffix}: paths with spaces, arguments, stdin, output")

    for name, source in {"fail.py": "assert False", "Fail.java": "class Fail { public static void main(String[] args) { assert false; } }", "broken.kt": "not valid Kotlin", "unsupported.txt": ""}.items():
        path = root / name
        path.write_text(source)
        assert subprocess.run([str(runner), str(path)], capture_output=True).returncode != 0, name
    assert subprocess.run([str(runner)], capture_output=True).returncode != 0
    assert subprocess.run([str(runner), str(root / "missing.py")], capture_output=True).returncode != 0
    print("PASS failure exits: assertions, compilation, unsupported/missing files, usage")

    rust = root / "123-Rust Exercise.rs"
    rust.write_text("#[test] fn passes() {}\n#[test] fn unfinished() { todo!() }")
    passed = subprocess.run([str(runner), str(rust), "passes"], capture_output=True, text=True)
    assert passed.returncode == 0 and "1 passed" in passed.stdout, passed.stderr
    failed = subprocess.run([str(runner), str(rust)], capture_output=True, text=True)
    assert failed.returncode != 0 and "1 failed" in failed.stdout, failed.stdout
    print("PASS Rust exercise discovery, filtering, and failure exits")
