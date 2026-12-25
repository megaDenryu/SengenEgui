//! @contract 固定する部品は、題の行の下に置き、中身がスクロールしても動かない。中身との境には線を引く。
//! @contract 部品は、置ける幅に収める。縮まない部品が幅を超える分は切り取り、枠を広げない。
//! @external egui の区切り線は使える幅いっぱいに広がり、置くと枠が置ける幅まで広がる。そのため、境の線は、描いた中身の幅が決まった後に、ここで引く。

use std::rc::Rc;

use super::モーダルの置き場所def::モーダルの置き場所;
use crate::tree::ノード;

/// @contract モーダルの固定する部品とは、題の行と中身の間に置く部品のことである。
pub(super) struct モーダルの固定する部品<M>(Box<ノード<M>>);

impl<M> モーダルの固定する部品<M> {
    pub(super) fn from部品(部品: ノード<M>) -> Self {
        Self(Box::new(部品))
    }
}

impl<M: Clone> モーダルの固定する部品<M> {
    /// @contract 置き場所が答えた矩形へ描き、描いた大きさを受け取った置き場所を返す。
    /// 同じ回の中で中身より先に描くので、キーボードと読み上げの順は、中身より前になる。
    pub(super) fn 描いて置く(
        &self,
        内側: &mut egui::Ui,
        置き場所: モーダルの置き場所,
        発行した応答: &mut Vec<M>,
    ) -> モーダルの置き場所 {
        let 矩形 = 置き場所.固定する部品を置ける矩形();
        置き場所.with固定した部品(self.描く(内側, 矩形, 発行した応答))
    }

    /// @contract 置ける矩形の左上から描き、描いた大きさを返す。
    fn 描く(
        &self,
        内側: &mut egui::Ui,
        置ける矩形: egui::Rect,
        発行した応答: &mut Vec<M>,
    ) -> egui::Vec2 {
        let mut 欄 = 内側.new_child(
            egui::UiBuilder::new()
                .id_salt("固定する部品")
                .max_rect(置ける矩形),
        );
        // @external 欄の枠の線は矩形の少し外へ出るので、egui がスクロールの切り取りに使う余りの分だけ広げて切り取る。
        let 余り = egui::Vec2::splat(内側.visuals().clip_rect_margin);
        欄.set_clip_rect(置ける矩形.expand2(余り).intersect(内側.clip_rect()));
        self.0.描画する(&mut 欄, 発行した応答);
        欄.min_rect().size()
    }
}

impl<M: 'static> モーダルの固定する部品<M> {
    pub(super) fn 写す<N: 'static>(
        self,
        応答を変換する: &Rc<dyn Fn(M) -> N>,
    ) -> モーダルの固定する部品<N> {
        モーダルの固定する部品(Box::new(
            self.0.rcで写す(Rc::clone(応答を変換する)),
        ))
    }
}

/// @contract 線の色と太さは、egui の区切り線と同じである。
pub(super) fn 境の線を引く(内側: &egui::Ui, 横: egui::Rangef, 縦の位置: f32) {
    let 線 = 内側.visuals().widgets.noninteractive.bg_stroke;
    内側.painter().hline(横, 縦の位置, 線);
}
