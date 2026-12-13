//! 指定された矩形の近くへ、親の並びに場所を取らずに子を描く。

use std::rc::Rc;

use crate::measure::{画素, 論理画素, 論理画素の矩形};
use crate::tree::ノード;

const 基準との間隔: 論理画素 = 画素(4.0);

/// 矩形の近くに重ねる領域型とは、画面の論理画素で指定した基準の矩形と、その近くに重ねる子の記述のことである。
/// 設計上の分類は M不変Data である。
pub struct 矩形の近くに重ねる領域型<M> {
    識別子: String,
    基準: 論理画素の矩形,
    子: Box<ノード<M>>,
}

impl<M> 矩形の近くに重ねる領域型<M> {
    pub(crate) fn 新規(
        識別子: String, 基準: 論理画素の矩形, 子: ノード<M>
    ) -> Self {
        Self {
            識別子,
            基準,
            子: Box::new(子),
        }
    }
}

impl<M: Clone> 矩形の近くに重ねる領域型<M> {
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 画面 = ui.ctx().screen_rect();
        let 基準 = self.基準.eguiへ渡す値();
        let (画面, 基準) = ui
            .ctx()
            .layer_transform_from_global(ui.layer_id())
            .map_or((画面, 基準), |変換| (変換 * 画面, 変換 * 基準));
        let 識別子 = ui.make_persistent_id(("矩形の近くに重ねる領域", &self.識別子));
        let 前の大きさ = ui.data(|記憶| 記憶.get_temp::<egui::Vec2>(識別子));
        let 左上 = 置く位置(基準, 画面, 前の大きさ.unwrap_or_default());
        let mut 設定 = egui::UiBuilder::new()
            .id_salt(識別子)
            .max_rect(egui::Rect::from_min_size(左上, 画面.size()))
            .layout(egui::Layout::top_down(egui::Align::Min));
        if 前の大きさ.is_none() {
            設定 = 設定.sizing_pass().invisible();
        }
        let mut 領域 = ui.new_child(設定);
        領域.set_clip_rect(画面);
        領域.style_mut().interaction.selectable_labels = false;

        // 親の層の末尾に描く。描画と入力を同じ層に置くと、ポップアップより下に収まり、文字の下の部品も押せる。
        if 領域.is_sizing_pass() {
            self.子.描画する(&mut 領域, &mut Vec::new());
        } else {
            self.子.描画する(&mut 領域, 発行した応答);
        }
        let 今の大きさ = 領域.min_size();
        if 前の大きさ != Some(今の大きさ) {
            ui.data_mut(|記憶| 記憶.insert_temp(識別子, 今の大きさ));
            ui.ctx().request_repaint();
        }
        領域.response()
    }
}

impl<M: 'static> 矩形の近くに重ねる領域型<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        変換: Rc<dyn Fn(M) -> N>,
    ) -> 矩形の近くに重ねる領域型<N> {
        矩形の近くに重ねる領域型::新規(self.識別子, self.基準, self.子.rcで写す(変換))
    }
}

fn 置く位置(基準: egui::Rect, 画面: egui::Rect, 大きさ: egui::Vec2) -> egui::Pos2 {
    let 大きさ = 大きさ.min(画面.size());
    let 間隔 = 基準との間隔.eguiへ渡す値();
    let 下 = 基準.bottom() + 間隔;
    let 上 = 基準.top() - 間隔 - 大きさ.y;
    let 縦 = if 下 + 大きさ.y > 画面.bottom() && 上 >= 画面.top() {
        上
    } else {
        下
    };
    egui::pos2(
        基準
            .left()
            .clamp(画面.left(), (画面.right() - 大きさ.x).max(画面.left())),
        縦.clamp(画面.top(), (画面.bottom() - 大きさ.y).max(画面.top())),
    )
}
