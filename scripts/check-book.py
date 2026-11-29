#!/usr/bin/env python3
"""核对书里摘录的代码还在原处 · Check that the code the book quotes is still in the code.

书里每段摘自真实代码的代码块，前一行写着出处：

    <!-- 摘自 relay/src/hook.rs -->
    ```rust
    ...
    ```

这个脚本逐段核对：代码块里的每一行（去掉首尾空白）都要按顺序、连续地出现在那个文件里。
单独一行 `// …` 表示中间省略了若干行。代码改了而书没改，检查就失败。

    python3 scripts/check-book.py           # 检查 docs/ 下全部 Markdown
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARK = re.compile(r"<!--\s*(?:摘自|from|aus)\s+(\S+)\s*-->")
SKIP = {"// …", "# …", "…"}


def blocks(text):
    lines = text.split("\n")
    for i, line in enumerate(lines):
        m = MARK.search(line)
        if not m:
            continue
        j = i + 1
        if j >= len(lines) or not lines[j].startswith("```"):
            yield m.group(1), None, i + 1
            continue
        body = []
        j += 1
        while j < len(lines) and not lines[j].startswith("```"):
            body.append(lines[j])
            j += 1
        yield m.group(1), body, i + 1


def found(body, source):
    want = [l.strip() for l in body if l.strip()]
    have = [l.strip() for l in source]
    pieces, cur = [], []
    for l in want:
        if l in SKIP:
            if cur:
                pieces.append(cur)
            cur = []
        else:
            cur.append(l)
    if cur:
        pieces.append(cur)
    at = 0
    for piece in pieces:
        hit = None
        for k in range(at, len(have) - len(piece) + 1):
            window = [h for h in have[k:] if h][: len(piece)]
            if window == piece:
                hit = k
                break
        if hit is None:
            return False, piece[0]
        at = hit + 1
    return True, None


def main():
    bad = 0
    count = 0
    for md in sorted((ROOT / "docs").rglob("*.md")) + sorted(ROOT.glob("README*.md")):
        for path, body, line in blocks(md.read_text(encoding="utf8")):
            count += 1
            where = f"{md.relative_to(ROOT)}:{line}"
            src = ROOT / path
            if body is None:
                print(f"✗ {where}: 出处后面不是代码块 · no code block after the mark")
                bad += 1
            elif not src.is_file():
                print(f"✗ {where}: 找不到 {path} · file not found")
                bad += 1
            else:
                ok, first = found(body, src.read_text(encoding="utf8").split("\n"))
                if not ok:
                    print(f"✗ {where}: {path} 里找不到这一段 · not found: {first}")
                    bad += 1
    print(f"{count - bad}/{count} 段摘录和代码一致 · excerpts match the code")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
