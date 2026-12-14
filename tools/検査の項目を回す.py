"""SengenEgui の検査の項目を、回し方ごとに順に回し、項目ごとの行と末尾の行を出す。

仕様
- 目的: GlobalAI の健康診断の入口(区切り・先端・定期)が、SengenEgui のログを読めるようにする。SengenEgui には xtask が無いので、cargo のコマンドを
  項目として順に回し、「<項目> を実行」「<項目> が失敗した」「全部の項目が成功した」の行を出す。入口が読む行の形は、
  `.claude/リポジトリ固有の事情/区切りの健康診断.md` の表 `["ログの行"]` にあり、この道具の出す行と同じ形に保つ
- 受け持つ範囲: 項目を決まった順に回して行を出すまで。判定(落ちたものを直すか)は、入口を打った大佐とメインセッションが行う
- 入力: 位置引数1つ。回し方の名前(区切り・マージ前・定期)。環境変数 CARGO_TARGET_DIR は、回し方が定期のときだけ必須で、絶対パスの `.../target` で渡す(定期は、この木の中身を消すため)
- 出力: 標準出力へ、cargo の出力と次の行を、起きた順に出す(標準エラー出力は標準出力へ混ぜる)
    [検査] <実行の表示> を実行
    [検査] <項目> が失敗した
    [検査] <項目> は <前提の項目> が落ちたので飛ばした
    [検査] 検査の全部の項目が成功した
    [検査] 検査のうち <数> 項目が失敗した: <項目>, <項目>
  項目が1つでも落ちたときは、末尾の行の前に、落ちた項目と飛ばした項目の行を同じ順でもう一度出す(入口が末尾の行を読むための形)
- 終了コード: 0 = 全部の項目が成功した。1 = 落ちた項目がある。2 = 引数の誤り
- 回し方の項目
    区切り: clippy(`-D warnings -A dead_code`)
    マージ前: fmt(`--check`)・clippy(`-D warnings`。dead_code も数える)。ビルドとテストはしない
    定期: ビルドの出力の全消去・clippy・test(`cargo test --tests`)。全消去が落ちたら、あとの項目は飛ばす
- ビルドの出力の全消去: CARGO_TARGET_DIR の中身を、ログのフォルダー `verify-logs` 以外は全部消し、`CACHEDIR.TAG` を書き直す。
  消せないものが1つでもあれば、ビルドを始める前に、消せなかったパスと理由を出して落ちる。CARGO_TARGET_DIR が指すフォルダーの名前が `target` でなければ、何も消さずに理由を出して落ちる。`verify-logs` の中は、更新から48時間を超えた `.log` と `.表.md` だけを消す
- 良いの物差し: 入口が「読めなかった」(終了コード3)で止まる日が無いこと
- 見つける者と改善の流れ: 入口が読めなかったときは、メインセッションが、この道具の行と設定の `["ログの行"]` を見比べて直す
"""
import argparse
import io
import os
import shutil
import stat
import subprocess
import sys
import time
from dataclasses import dataclass
from enum import Enum
from pathlib import Path
from typing import Callable, Final

行の頭: Final = "[検査]"
出力の木の環境変数: Final = "CARGO_TARGET_DIR"
出力の木のフォルダーの名前: Final = "target"
ログのフォルダーの名前: Final = "verify-logs"
ログを残す秒: Final = 2 * 24 * 60 * 60
キャッシュのタグの中身: Final = (
    "Signature: 8a477f597d28d172789f06886806bc55\n"
    "# This file is a cache directory tag created by cargo.\n"
    "# For information about cache directory tags see https://bford.info/cachedir/\n"
)
全消去の項目名: Final = "ビルドの出力の全消去"


class 回し方(Enum):
    区切り = "区切り"
    マージ前 = "マージ前"
    定期 = "定期"


@dataclass(frozen=True)
class 項目:
    名前: str
    実行の表示: str
    前提の項目: tuple[str, ...]  # この項目より先に通っていなければならない項目の名前
    動かす: Callable[[], bool]  # 成功したら True。失敗の理由は、動かした中で標準出力へ出す


@dataclass(frozen=True)
class 通った:
    pass


@dataclass(frozen=True)
class 落ちた:
    pass


@dataclass(frozen=True)
class 飛ばした:
    落ちていた前提: str


段の経過 = 通った | 落ちた | 飛ばした


@dataclass(frozen=True)
class 項目の経過:
    項目の名前: str
    経過: 段の経過


@dataclass(frozen=True)
class 全消去の問題:
    パス: Path
    理由: str


class 全消去できないError(Exception):
    """全消去の前提(出力の木の指定)が足りないことを表す"""


def 行を出す(本文: str) -> None:
    print(本文, flush=True)


def cargoの項目(名前: str, 引数一覧: list[str], 前提の項目: tuple[str, ...]) -> 項目:
    コマンド = ["cargo", *引数一覧]
    return 項目(名前=名前, 実行の表示=" ".join(コマンド), 前提の項目=前提の項目, 動かす=lambda: コマンドを動かす(コマンド))


def コマンドを動かす(コマンド: list[str]) -> bool:
    """コマンドを動かし、標準エラー出力を標準出力へ混ぜて流す。起動できなければ理由を出して失敗にする"""
    try:
        return subprocess.run(コマンド, stderr=subprocess.STDOUT, check=False).returncode == 0
    except OSError as 誤り:
        行を出す(f"{行の頭} コマンドを起動できなかった: {' '.join(コマンド)}: {誤り}")
        return False


def 出力の木を読む(環境変数の表: dict[str, str]) -> Path:
    指定 = 環境変数の表.get(出力の木の環境変数)
    if not 指定:
        raise 全消去できないError(f"環境変数 {出力の木の環境変数} が無い。全消去する木を決められない")
    パス = Path(指定)
    if not パス.is_absolute():
        raise 全消去できないError(f"環境変数 {出力の木の環境変数} が絶対パスでない({指定})。相対パスは、動かす場所で別の木を指すので消さない")
    if パス.name != 出力の木のフォルダーの名前:
        raise 全消去できないError(
            f"環境変数 {出力の木の環境変数} が指すフォルダーの名前が {出力の木のフォルダーの名前} でない({指定})。広いフォルダーの直下を全部消してデータを失わないため、何も消さない"
        )
    return パス


def 読み取り専用を外して消し直す(消す関数: Callable[[str], object], パス: str, _例外の情報: object) -> None:
    os.chmod(パス, stat.S_IWRITE)
    消す関数(パス)


def ディレクトリを消す(パス: Path) -> None:
    if sys.version_info >= (3, 12):
        shutil.rmtree(パス, onexc=読み取り専用を外して消し直す)
    else:
        shutil.rmtree(パス, onerror=読み取り専用を外して消し直す)


def パスを消す(パス: Path) -> None:
    if パス.is_dir() and not パス.is_symlink():
        ディレクトリを消す(パス)
    else:
        パス.unlink()


def 中身を消せるだけ消す(出力の木: Path) -> tuple[int, list[全消去の問題]]:
    """出力の木の直下のパスを、ログのフォルダー以外は全部消そうとする。消した数と、消せなかった問題を返す"""
    try:
        直下のパス一覧 = sorted(出力の木.iterdir())
    except OSError as 誤り:
        return 0, [全消去の問題(出力の木, f"中身を読めなかった: {誤り}")]
    消した数 = 0
    問題一覧: list[全消去の問題] = []
    for 直下のパス in 直下のパス一覧:
        if 直下のパス.name == ログのフォルダーの名前:
            continue
        try:
            パスを消す(直下のパス)
            消した数 += 1
        except OSError as 誤り:
            問題一覧.append(全消去の問題(直下のパス, f"消せなかった: {誤り}"))
    return 消した数, 問題一覧


def 古いログか(ファイル: Path, いま: float) -> bool:
    """更新から48時間を超えた `.log` と `.表.md` か。時計が戻っていて更新が未来のものは、超えていないとして残す"""
    ログのファイルか = ファイル.is_file() and (ファイル.suffix == ".log" or ファイル.name.endswith(".表.md"))
    return ログのファイルか and いま - ファイル.stat().st_mtime > ログを残す秒


def 古いログを消せるだけ消す(ログのフォルダー: Path, いま: float) -> tuple[int, list[全消去の問題]]:
    if not ログのフォルダー.is_dir():
        return 0, []
    try:
        ファイル一覧 = sorted(ログのフォルダー.iterdir())
    except OSError as 誤り:
        return 0, [全消去の問題(ログのフォルダー, f"中身を読めなかった: {誤り}")]
    消した数 = 0
    問題一覧: list[全消去の問題] = []
    for ファイル in ファイル一覧:
        try:
            if 古いログか(ファイル, いま):
                ファイル.unlink()
                消した数 += 1
        except OSError as 誤り:
            問題一覧.append(全消去の問題(ファイル, f"古いログを消せなかった: {誤り}"))
    return 消した数, 問題一覧


def キャッシュのタグを書き直す(出力の木: Path) -> list[全消去の問題]:
    タグ = 出力の木 / "CACHEDIR.TAG"
    try:
        出力の木.mkdir(parents=True, exist_ok=True)
        タグ.write_bytes(キャッシュのタグの中身.encode("utf-8"))
    except OSError as 誤り:
        return [全消去の問題(タグ, f"書き直せなかった: {誤り}")]
    return []


def 全消去の結果の行(消した数: int, 古いログを消した数: int, 問題の数: int) -> str:
    """全部消せたときだけ「全消去した」と書く。残ったものがあれば、消した数と残った数を書く"""
    if 問題の数 == 0:
        return f"{行の頭} ビルドの出力を全消去した: 消した {消した数} 件・消した古いログ {古いログを消した数} 本"
    return f"{行の頭} ビルドの出力の全消去は終わらなかった: 消した {消した数} 件・消した古いログ {古いログを消した数} 本・残った問題 {問題の数} 件"


def 出力の木を全消去する(出力の木: Path) -> bool:
    try:
        出力の木.mkdir(parents=True, exist_ok=True)
    except OSError as 誤り:
        行を出す(f"{行の頭} 全消去できなかった: {出力の木.as_posix()}: 出力の木を作れなかった: {誤り}")
        return False
    消した数, 消せなかった一覧 = 中身を消せるだけ消す(出力の木)
    古いログを消した数, 古いログの問題 = 古いログを消せるだけ消す(出力の木 / ログのフォルダーの名前, time.time())
    問題一覧 = [*消せなかった一覧, *古いログの問題, *キャッシュのタグを書き直す(出力の木)]
    行を出す(全消去の結果の行(消した数, 古いログを消した数, len(問題一覧)))
    for 問題 in 問題一覧:
        行を出す(f"{行の頭} 全消去できなかった: {問題.パス.as_posix()}: {問題.理由}")
    return not 問題一覧


def ビルドの出力を全消去する() -> bool:
    try:
        出力の木 = 出力の木を読む(dict(os.environ))
    except 全消去できないError as 誤り:
        行を出す(f"{行の頭} {誤り}")
        return False
    return 出力の木を全消去する(出力の木)


def 全消去の項目() -> 項目:
    return 項目(名前=全消去の項目名, 実行の表示=全消去の項目名, 前提の項目=(), 動かす=ビルドの出力を全消去する)


def 回し方の項目を決める(今の回し方: 回し方) -> list[項目]:
    clippyの引数 = ["clippy", "--all-targets", "--", "-D", "warnings"]
    match 今の回し方:
        case 回し方.区切り:
            return [cargoの項目("clippy", [*clippyの引数, "-A", "dead_code"], ())]
        case 回し方.マージ前:
            return [cargoの項目("fmt", ["fmt", "--all", "--", "--check"], ()), cargoの項目("clippy", clippyの引数, ())]
        case 回し方.定期:
            全消去 = 全消去の項目()
            return [全消去, cargoの項目("clippy", clippyの引数, (全消去.名前,)), cargoの項目("test", ["test", "--tests"], (全消去.名前,))]


def 通らなかった前提を探す(今の項目: 項目, 記録一覧: list[項目の経過]) -> str | None:
    """前提の項目のうち、通らなかった(落ちたか飛ばした)最初のものの名前を返す。無ければ None(動かしてよい)"""
    通らなかった名前 = {記録.項目の名前 for 記録 in 記録一覧 if not isinstance(記録.経過, 通った)}
    return next((前提 for 前提 in 今の項目.前提の項目 if 前提 in 通らなかった名前), None)


def 経過の行(項目の名前: str, 経過: 段の経過) -> str | None:
    match 経過:
        case 通った():
            return None
        case 落ちた():
            return f"{行の頭} {項目の名前} が失敗した"
        case 飛ばした(落ちていた前提):
            return f"{行の頭} {項目の名前} は {落ちていた前提} が落ちたので飛ばした"


def 項目を回すか飛ばす(今の項目: 項目, 記録一覧: list[項目の経過]) -> 段の経過:
    落ちていた前提 = 通らなかった前提を探す(今の項目, 記録一覧)
    if 落ちていた前提 is not None:
        return 飛ばした(落ちていた前提)
    行を出す(f"{行の頭} {今の項目.実行の表示} を実行")
    return 通った() if 今の項目.動かす() else 落ちた()


def 項目の列を回す(項目一覧: list[項目]) -> list[項目の経過]:
    記録一覧: list[項目の経過] = []
    for 今の項目 in 項目一覧:
        経過 = 項目を回すか飛ばす(今の項目, 記録一覧)
        記録一覧.append(項目の経過(今の項目.名前, 経過))
        行 = 経過の行(今の項目.名前, 経過)
        if 行:
            行を出す(行)
    return 記録一覧


def 要約を出す(記録一覧: list[項目の経過]) -> int:
    """全部通ったら成功の行を出して 0 を返す。落ちた項目があれば、項目ごとの行をもう一度出し、数と名前の行を足して 1 を返す"""
    落ちた名前 = [記録.項目の名前 for 記録 in 記録一覧 if isinstance(記録.経過, 落ちた)]
    if not 落ちた名前:
        行を出す(f"{行の頭} 検査の全部の項目が成功した")
        return 0
    for 記録 in 記録一覧:
        行 = 経過の行(記録.項目の名前, 記録.経過)
        if 行:
            行を出す(行)
    行を出す(f"{行の頭} 検査のうち {len(落ちた名前)} 項目が失敗した: {', '.join(落ちた名前)}")
    return 1


def 引数を読む(引数一覧: list[str]) -> 回し方:
    読み手 = argparse.ArgumentParser(description="SengenEgui の検査の項目を、回し方ごとに回す")
    読み手.add_argument("回し方", choices=[一つ.value for 一つ in 回し方], help="区切り・マージ前・定期のどれか")
    return 回し方(読み手.parse_args(引数一覧).回し方)


def main() -> int:
    if isinstance(sys.stdout, io.TextIOWrapper):
        sys.stdout.reconfigure(encoding="utf-8")
    今の回し方 = 引数を読む(sys.argv[1:])
    return 要約を出す(項目の列を回す(回し方の項目を決める(今の回し方)))


if __name__ == "__main__":
    sys.exit(main())
