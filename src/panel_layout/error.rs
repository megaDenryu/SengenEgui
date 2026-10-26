//! パネルの並べ方の失敗。枠と並べ方を作るときの失敗と、並べ方へ操作を当てるときの失敗を、呼び出し側が分けて扱えるよう別の型にする。

/// 枠の生成Errorとは、タブの並びから枠を作れなかった理由のことである。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum 枠の生成Error {
    /// タブが1つも無い。
    タブが無い,
    /// 前に出すタブの番号がタブの数以上である。
    前のタブが範囲の外,
}

/// 並べ方の生成Errorとは、枠の木やウインドウの並びからパネルの並べ方を作れなかった理由のことである。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum 並べ方の生成Error {
    /// 同じパネルを2つ以上の場所に置いた。
    パネルが重なる,
    /// 2つのメインでないウインドウが同じ番号を持つ。
    ウインドウの番号が重なる,
    /// メインでないウインドウの番号が、次に配る番号以上である。
    ウインドウの番号がまだ配られていない,
}

/// 操作の適用Errorとは、パネルの並べ方へ操作を当てられなかった理由のことである。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum 操作の適用Error {
    /// 操作が指すパネルが開いていない。
    パネルが開いていない,
    /// 足そうとしたパネルが既に開いている。
    パネルが既に開いている,
    /// 操作が指すメインでないウインドウが無い。
    ウインドウが無い,
}

impl std::fmt::Display for 枠の生成Error {
    fn fmt(&self, 出力: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::タブが無い => write!(出力, "枠にはタブが1つ以上要るが、タブが無い"),
            Self::前のタブが範囲の外 => {
                write!(出力, "前に出すタブの番号がタブの数以上である")
            }
        }
    }
}

impl std::fmt::Display for 並べ方の生成Error {
    fn fmt(&self, 出力: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::パネルが重なる => write!(出力, "同じパネルが2つ以上の場所に置かれている"),
            Self::ウインドウの番号が重なる => {
                write!(出力, "2つのメインでないウインドウが同じ番号を持つ")
            }
            Self::ウインドウの番号がまだ配られていない => {
                write!(
                    出力,
                    "メインでないウインドウの番号が、次に配る番号以上である"
                )
            }
        }
    }
}

impl std::fmt::Display for 操作の適用Error {
    fn fmt(&self, 出力: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::パネルが開いていない => write!(出力, "操作が指すパネルが開いていない"),
            Self::パネルが既に開いている => {
                write!(出力, "足そうとしたパネルが既に開いている")
            }
            Self::ウインドウが無い => {
                write!(出力, "操作が指すメインでないウインドウが無い")
            }
        }
    }
}

impl std::error::Error for 枠の生成Error {}
impl std::error::Error for 並べ方の生成Error {}
impl std::error::Error for 操作の適用Error {}
