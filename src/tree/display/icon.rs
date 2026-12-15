//! アイコンの表示。大きさはスタイルの文字サイズ（既定は本文の文字の大きさ）の正方形に収め、色は貼るときに文字の色で塗る。
//! 色はテクスチャへ焼き込まないため、色を変えても描き直さない。SVG が読めなければ、失敗の印を出して理由を見せる。

use crate::icon::{アイコン, アイコンの不正};
use crate::measure::{大きさの見積もり, 縦横の論理画素, 論理画素};
use crate::style::スタイル;
use crate::theme::選ばれた項目と範囲選択の色;
use crate::tree::display::画像型;
use crate::tree::大きさを見積もる材料;

/// アイコン型とは、SVG から描いたアイコンを表示する部品の記述のことである。
pub struct アイコン型 {
    アイコン: アイコン,
    装飾値: スタイル,
    強調色の上: bool,
}

impl アイコン型 {
    pub(crate) fn 新規(アイコン: アイコン) -> Self {
        Self {
            アイコン,
            装飾値: スタイル::無指定,
            強調色の上: false,
        }
    }

    /// 装飾を適用する。使う項目は文字サイズ（アイコンの1辺の大きさ）・文字色（アイコンの色）・弱い（淡い文字の色）である。
    pub fn 装飾(mut self, 指定: スタイル) -> Self {
        self.装飾値 = 指定;
        self
    }

    /// 強調色の地の上に置くアイコンにする。色は、テーマが決めた強調色の上の文字色になる（決まっていなければ強い文字色）。
    /// 装飾の文字色を指定していれば、そちらが優先される。
    pub fn 強調色の上に置く(mut self) -> Self {
        self.強調色の上 = true;
        self
    }

    // 大きさの見積もり。描く大きさは、SVG の縦横比で1辺の長さの正方形に収めた大きさである。SVG の寸法だけを読んで求め、テクスチャは作らない。
    // SVG が読めないときは、描くときと同じく、同じ1辺の長さの正方形の、失敗の印の大きさを返す。
    pub(crate) fn 大きさを見積もる(
        &self,
        材料: &大きさを見積もる材料,
    ) -> 大きさの見積もり {
        let 一辺 = 見積もりの一辺の大きさ(材料, &self.装飾値);
        大きさの見積もり::大きさ(
            材料
                .アイコンの計測()
                .アイコンの寸法を求める(&self.アイコン, 一辺)
                .unwrap_or_else(|_| 縦横の論理画素::生成する(一辺, 一辺)),
        )
    }

    pub(crate) fn 描画する(&self, ui: &mut egui::Ui) -> egui::Response {
        let 大きさ = 一辺の大きさ(ui, &self.装飾値);
        let 色 = アイコンの色(ui, &self.装飾値, self.強調色の上);
        match self.アイコン.テクスチャを得る(ui.ctx(), 大きさ) {
            Ok(参照) => ui.add(画像を組む(参照.into(), 大きさ).tint(色)),
            Err(不正) => 失敗の印を描く(ui, 大きさ, &不正),
        }
    }
}

/// アイコンの1辺の論理の大きさ。装飾の文字サイズ、無ければ本文の文字の大きさである。
pub(crate) fn 一辺の大きさ(ui: &egui::Ui, 装飾: &スタイル) -> 論理画素 {
    装飾.文字サイズ.unwrap_or_else(|| {
        論理画素::生成する(egui::TextStyle::Body.resolve(ui.style()).size)
    })
}

/// 見積もりでのアイコンの1辺の論理の大きさ。`一辺の大きさ` と同じく、装飾の文字サイズ、無ければ本文の文字の大きさである。
pub(crate) fn 見積もりの一辺の大きさ(
    材料: &大きさを見積もる材料,
    装飾: &スタイル,
) -> 論理画素 {
    装飾.文字サイズ.unwrap_or_else(|| 材料.本文の文字の大きさ())
}

/// アイコンを貼るときの色。装飾の文字色、無ければ強調色の上に置くときはテーマの強調色の上の文字色、それ以外は本文の文字色（弱いなら淡い文字色）である。
pub(crate) fn アイコンの色(
    ui: &egui::Ui,
    装飾: &スタイル,
    強調色の上: bool,
) -> egui::Color32 {
    if let Some(色) = 装飾.文字色 {
        return 色;
    }
    if 強調色の上 {
        return 選ばれた項目と範囲選択の色::一時記憶から読む(ui)
            .選ばれた項目の文字色()
            .unwrap_or_else(|| ui.visuals().strong_text_color());
    }
    if 装飾.弱い == Some(true) {
        ui.visuals().weak_text_color()
    } else {
        ui.visuals().text_color()
    }
}

/// 覚えたテクスチャから、1辺の大きさに縦横比を保って収めた画像を組む。
pub(crate) fn 画像を組む(
    出所: crate::tree::display::画像の出所,
    大きさ: 論理画素,
) -> egui::Image<'static> {
    画像型::新規(出所)
        .表示寸法(縦横の論理画素::生成する(大きさ, 大きさ))
        .egui部品を組む()
}

/// 描けなかったアイコンの代わりに、エラー色の枠とばつ印を同じ大きさで描き、ポインタを乗せると理由を見せる。
pub(crate) fn 失敗の印を描く(
    ui: &mut egui::Ui,
    大きさ: 論理画素,
    不正: &アイコンの不正,
) -> egui::Response {
    let 辺 = 大きさ.eguiへ渡す値();
    let (矩形, 反応) = ui.allocate_exact_size(egui::vec2(辺, 辺), egui::Sense::hover());
    失敗の印を矩形へ描く(ui, 矩形);
    反応.on_hover_text(不正.to_string())
}

/// 描けなかったアイコンの代わりに、エラー色の枠とばつ印を、渡された矩形へ描く。場所は取らず、理由の表示も付けない。
/// 見出しの行のように、自分で矩形を決めて置く部品が使う。
pub(crate) fn 失敗の印を矩形へ描く(ui: &egui::Ui, 矩形: egui::Rect) {
    let 線 = egui::Stroke::new(1.0, ui.visuals().error_fg_color);
    let 描き手 = ui.painter();
    描き手.rect_stroke(矩形, 0.0, 線, egui::StrokeKind::Inside);
    描き手.line_segment([矩形.left_top(), 矩形.right_bottom()], 線);
    描き手.line_segment([矩形.right_top(), 矩形.left_bottom()], 線);
}
