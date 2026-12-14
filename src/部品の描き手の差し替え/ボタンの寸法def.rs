//! ボタンの寸法。egui へ渡すボタンの内余白と、egui が決めるボタンの高さの組である。

use crate::measure::{縦横の論理画素, 論理画素};

/// ボタンの寸法とは、egui へ渡すボタンの内余白と、egui が決めるボタンの高さの組のことである。
#[derive(Clone, Copy)]
pub(crate) struct ボタンの寸法 {
    /// egui の `button_padding` へ渡す内余白。
    pub(crate) 内余白: 縦横の論理画素,
    /// egui が描くボタンの矩形の高さ。
    pub(crate) 高さ: 論理画素,
}
