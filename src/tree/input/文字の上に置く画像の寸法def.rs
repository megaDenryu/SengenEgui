//! @coupled アイコンを文字の上に置いた選択ボタンを、描くとき(`selectable/アイコンを上に置いた中身def.rs`)と、描く前に大きさを見積もるとき(`文字つきボタンの見積もりdef.rs`)が、この式を通る。

use crate::measure::{縦横の論理画素, 論理画素};

#[derive(Clone, Copy)]
pub(super) struct 文字の上に置く画像の寸法 {
    pub(super) 大きさ: 縦横の論理画素,
    pub(super) 文字との間: 論理画素,
}

impl 文字の上に置く画像の寸法 {
    pub(super) fn calc中身の高さ(self, 文字の高さ: 論理画素) -> 論理画素 {
        self.大きさ.縦 + self.文字との間 + 文字の高さ
    }

    pub(super) fn calc中身の大きさ(
        self,
        文字の大きさ: 縦横の論理画素,
    ) -> 縦横の論理画素 {
        縦横の論理画素::生成する(
            self.大きさ.横.大きい方(文字の大きさ.横),
            self.calc中身の高さ(文字の大きさ.縦),
        )
    }
}
