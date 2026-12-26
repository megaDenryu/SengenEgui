//! 描き手の文字の色。部品の描き手が答えた、ボタンの文字と前のアイコンの色の組である。

use crate::色;

/// 描き手の文字の色とは、部品の描き手が答えた、ボタンの文字と前のアイコンの色の組のことである。
/// 描き手が当たっていないか、答えない色は None である。
#[derive(Clone, Copy, Default)]
pub(crate) struct 描き手の文字の色 {
    pub(super) 押せるとき: Option<色>,
    pub(super) 使えないとき: Option<色>,
}

impl 描き手の文字の色 {
    /// egui の薄めを掛けずに使う、押せないボタンの色。押せるボタンと、描き手が答えないときは None である。
    pub(super) fn find薄めない色(self, 押せないか: bool) -> Option<色> {
        self.使えないとき.filter(|_| 押せないか)
    }
}
