//! 型を消した容器。パネルを並べる容器はパネルを見分ける値の型で汎用だが、ノードの列挙は型引数を応答しか持てないため、
//! ノードへ変換する時点で描画の手続きを閉包へ閉じ込めて、その型を消す。入力の族の `型を消した入力型` と同じ形である。

use std::rc::Rc;

use crate::tree::input::erased::{描画する手続き, 描画の結果};

/// 型を消した容器型とは、パネルを見分ける値の型を閉包へ閉じ込めた容器のことである。
pub struct 型を消した容器型<M> {
    描画する: 描画する手続き<M>,
}

impl<M> 型を消した容器型<M> {
    pub(crate) fn 新規(描画する: 描画する手続き<M>) -> Self {
        Self { 描画する }
    }

    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 結果 = (self.描画する)(ui);
        発行した応答.extend(結果.発行する応答);
        結果.反応
    }
}

impl<M: 'static> 型を消した容器型<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> 型を消した容器型<N> {
        let 元の描画する = self.描画する;
        型を消した容器型 {
            描画する: Box::new(move |ui| {
                let 結果 = 元の描画する(ui);
                描画の結果 {
                    反応: 結果.反応,
                    発行する応答: 結果
                        .発行する応答
                        .into_iter()
                        .map(&*応答を変換する)
                        .collect(),
                }
            }),
        }
    }
}
