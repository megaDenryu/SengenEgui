//! 画素の位置。テクスチャの中の1画素を、左上の画素を原点として画素の個数で指す値であり、論理画素の位置と混同しないために型で分ける。

/// 画素の位置とは、テクスチャの左上の画素を原点として、右へ数えた画素の個数と下へ数えた画素の個数の組のことである。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct 画素の位置 {
    横: u32,
    縦: u32,
}

impl 画素の位置 {
    /// 左上の画素の位置。
    pub const 原点: Self = Self { 横: 0, 縦: 0 };

    /// 右へ数えた画素の個数と、下へ数えた画素の個数から位置を作る。
    pub const fn 生成する(横: u32, 縦: u32) -> Self {
        Self { 横, 縦 }
    }

    /// 右へ数えた画素の個数。
    pub const fn 横(self) -> u32 {
        self.横
    }

    /// 下へ数えた画素の個数。
    pub const fn 縦(self) -> u32 {
        self.縦
    }

    /// egui の部分更新の位置（横・縦の順の usize の組）。usize が32ビットより狭い環境で収まらなければ None を返す。
    pub(crate) fn eguiへ渡す値(self) -> Option<[usize; 2]> {
        Some([
            usize::try_from(self.横).ok()?,
            usize::try_from(self.縦).ok()?,
        ])
    }
}

impl std::fmt::Display for 画素の位置 {
    fn fmt(&self, 出力: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(出力, "({}, {})画素目", self.横, self.縦)
    }
}
