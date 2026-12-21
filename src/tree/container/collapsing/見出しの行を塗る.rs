//! 見出しの行を塗る。担当する工程は、置いた1行の反応の矩形へ、地・開閉の印・意味の記号・文字を描く計算である。
//! 受け取るのは描く Ui・1行の反応・行の中身・開き具合で、記号を描けなかったときは、その理由を返す。置き方は `見出しの行を描く.rs` にある。

use egui::collapsing_header::paint_default_icon;

use super::行の中身def::行の中身;
use super::見出しの見た目def::見出しの見た目;
use crate::icon::アイコンの不正;
use crate::tree::display::icon::{失敗の印を矩形へ描く, 画像を組む};

impl 見出しの見た目 {
    /// 1行の地を、装飾の背景色（背景色のテーマ指定を含む）で、1行の矩形いっぱいに塗る。地を塗る指定が無ければ何もしない。角の丸みは装飾の角丸、無ければ egui の部品の角の丸みである。
    pub(super) fn 地を塗る(&self, ui: &egui::Ui, 反応: &egui::Response) {
        let Some(色) = self.装飾値.塗る色を取得する(ui.visuals()) else {
            return;
        };
        let 角丸 = self
            .装飾値
            .角丸
            .map_or(ui.style().interact(反応).corner_radius, |丸み| {
                egui::CornerRadius::same(丸み.eguiへ渡す値())
            });
        ui.painter().rect_filled(反応.rect, 角丸, 色);
    }

    /// 開閉の印・意味の記号・文字をこの順に、中身の矩形（1行から、描き手が文字の下に空けた帯を除いた矩形）の縦の中央へ描く。記号を描けなかったときは失敗の印を描き、その理由を返す。
    pub(super) fn 中身を描く(
        &self,
        ui: &mut egui::Ui,
        反応: &egui::Response,
        中身の矩形: egui::Rect,
        中身: &行の中身,
        開き具合: f32,
    ) -> Option<アイコンの不正> {
        let 見た目 = *ui.style().interact(反応);
        開閉の印を描く(ui, 反応, 中身の矩形, 開き具合);
        let 色 = self.文字の色(ui, &見た目);
        let 不正 = self.記号を描く(ui, 中身の矩形, 中身, 色);
        let 文字の位置 = egui::pos2(
            中身の矩形.min.x + 中身.文字の左の余白(ui),
            中身の矩形.center().y - 中身.組版.size().y / 2.0,
        );
        ui.painter().galley(文字の位置, 中身.組版.clone(), 色);
        不正
    }

    /// 装飾の文字色、無ければ弱い指定の淡い文字色、それ以外は見出しの行の状態（ポインタが乗っているなど）に応じた文字色である。
    fn 文字の色(&self, ui: &egui::Ui, 見た目: &egui::style::WidgetVisuals) -> egui::Color32 {
        if let Some(色) = self.装飾値.文字色 {
            return 色;
        }
        if self.装飾値.弱い == Some(true) {
            return ui.visuals().weak_text_color();
        }
        見た目.text_color()
    }

    /// 意味の記号を、開閉の印の右、行の縦の中央へ描く。色は文字と同じである。描けなかったときは失敗の印を描き、理由を返す。
    fn 記号を描く(
        &self,
        ui: &egui::Ui,
        行の矩形: egui::Rect,
        中身: &行の中身,
        色: egui::Color32,
    ) -> Option<アイコンの不正> {
        let (アイコン, 一辺) = self.前のアイコン.zip(中身.記号の一辺)?;
        let 長さ = 一辺.eguiへ渡す値();
        let 左上 = egui::pos2(
            行の矩形.min.x + ui.spacing().indent,
            行の矩形.center().y - 長さ / 2.0,
        );
        let 記号の矩形 = egui::Rect::from_min_size(左上, egui::vec2(長さ, 長さ));
        match アイコン.テクスチャを得る(ui.ctx(), 一辺) {
            Ok(参照) => {
                画像を組む(参照.into(), 一辺)
                    .tint(色)
                    .paint_at(ui, 記号の矩形);
                None
            }
            Err(不正) => {
                失敗の印を矩形へ描く(ui, 記号の矩形);
                Some(不正)
            }
        }
    }
}

/// 開閉の印（egui の三角）を、中身の矩形の左端の開閉の印の幅の中央へ描く。
fn 開閉の印を描く(
    ui: &mut egui::Ui,
    反応: &egui::Response,
    中身の矩形: egui::Rect,
    開き具合: f32,
) {
    let (mut 印の矩形, _) = ui.spacing().icon_rectangles(中身の矩形);
    印の矩形.set_center(egui::pos2(
        中身の矩形.left() + ui.spacing().indent / 2.0,
        中身の矩形.center().y,
    ));
    paint_default_icon(ui, 開き具合, &反応.clone().with_new_rect(印の矩形));
}
