//! egui のウィンドウの層で、枠の地の次に題の行の地を描く。

use egui::emath::Numeric;

use crate::layer::重なりの層;

use super::{
    ダイアログの描き手, 取った場所, 指定された面, 部品の状態, 部品の種類
};

impl ダイアログの描き手 {
    pub(crate) fn ウィンドウの場所を取る(
        &self,
        ui: &egui::Ui,
        識別子: egui::Id,
    ) -> Option<(取った場所, 取った場所)> {
        let Self::当たっている { 描き手, .. } = self else {
            return None;
        };
        // egui は最初の回を採寸に使い、題の行と中身の両方を隠す。
        egui::AreaState::load(ui.ctx(), 識別子)?.size?;
        // 折り畳むと Window::show が中身のクロージャを呼ばないので、先に層を取る。
        let 層 = 重なりの層::浮かぶウィンドウ.egui上の層(識別子);
        let 筆 = ui.ctx().layer_painter(層);
        Some((
            取った場所::from描き手と筆(ui, 描き手.clone(), 筆.clone()),
            取った場所::from描き手と筆(ui, 描き手.clone(), 筆),
        ))
    }

    pub(crate) fn ウィンドウの図形を入れる(
        &self,
        (枠の場所, 題の場所): (取った場所, 取った場所),
        結果: &egui::InnerResponse<Option<f32>>,
        表題: &str,
    ) {
        let Self::当たっている { 枠, .. } = self else {
            return;
        };
        let 本体 = &結果.response.ctx;
        let 様式 = 本体.style();
        let 文字の高さ =
            本体.fonts(|書体| egui::RichText::new(表題).heading().font_height(書体, &様式));
        // egui::Window が題の行に取る高さと、枠線の内側の位置を使う。
        let 高さ = 文字の高さ.max(様式.spacing.interact_size.y) + 枠.inner_margin.sum().y;
        let 行の範囲 = (結果.response.rect - 枠.outer_margin).shrink(枠.stroke.width);
        let 題の矩形 = egui::Rect::from_min_size(行の範囲.min, egui::vec2(行の範囲.width(), 高さ));
        let 不透明度 = 結果
            .inner
            .unwrap_or_else(|| 折り畳んだ枠の不透明度(&結果.response));
        枠の場所.不透明度を当てる(不透明度).図形を入れる(
            部品の種類::ダイアログ,
            結果.response.rect,
            部品の状態::default(),
            指定された面::無し,
        );
        題の場所.不透明度を当てる(不透明度).図形を入れる(
            部品の種類::ウィンドウの題の行,
            題の矩形,
            部品の状態::from題の行(題の矩形, &結果.response, 結果.inner.is_some()),
            指定された面::無し,
        );
    }
}

fn 折り畳んだ枠の不透明度(反応: &egui::Response) -> f32 {
    let 本体 = &反応.ctx;
    let Some(表示した時刻) =
        egui::AreaState::load(本体, 反応.layer_id.id).and_then(|状態| 状態.last_became_visible_at)
    else {
        return 1.0;
    };
    let 経過時間 =
        本体.input(|入力| f32::from_f64(入力.time - 表示した時刻) + 入力.predicted_dt / 2.0);
    let 不透明度 = egui::remap_clamp(経過時間, 0.0..=本体.style().animation_time, 0.0..=1.0);
    egui::emath::easing::quadratic_out(不透明度)
}
