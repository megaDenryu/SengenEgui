//! 前のアイコンか画像を持てる文字つきボタン(ボタンと選択ボタン)が共有する、前の絵の扱い。
//! 担当は、文字と前の絵と説明の組から、egui のボタンの土台と、ホバーで出す説明と、アイコンを描けなかった理由を作ることである。
//! 面の塗り・枠・最小幅・選ばれているかは、呼び出す側(ボタンの部品を組む・選択ボタンの部品を組む)が土台へ重ねる。

use super::前のアイコンの描画error::前のアイコンの描画Error;
use super::前の絵kind::前の絵Kind;
use crate::measure::論理画素;
use crate::style::スタイル;
use crate::tree::display::icon::一辺の大きさ;
use crate::tree::読み上げの名前def::読み上げの名前;
use crate::部品の描き手の差し替え::部品の種類;

/// 前のアイコン付きの文字とは、ボタンか選択ボタンが持つ、表示文字列と前の絵(アイコンか画像)と説明の組のことである。
/// 説明は、文字を持たないアイコンだけの部品が必ず持つ。文字を持つ部品は持たない。
pub(super) struct 前のアイコン付きの文字<'a> {
    pub(super) 表示文字列: &'a str,
    pub(super) 前の絵: Option<前の絵Kind>,
    pub(super) 前のアイコンの一辺指定: Option<論理画素>,
    pub(super) 説明: Option<&'a str>,
}

impl<'a> 前のアイコン付きの文字<'a> {
    /// 文字を持たず、前の絵だけを持つか。
    fn アイコンだけか(&self) -> bool {
        self.表示文字列.is_empty() && self.前の絵.is_some()
    }

    /// 文字も説明も持たず、前のアイコンだけを付けたか。説明を持たない押せるアイコンになるため、アイコンを描かず、失敗の印の「?」を置く。
    fn 説明の無いアイコンだけか(&self) -> bool {
        self.アイコンだけか() && self.説明.is_none()
    }

    /// 描き手へ渡す種類。文字を持たず、アイコンと説明を持つ部品はアイコンのボタン、それ以外はボタンである。
    pub(super) fn 描き手へ渡す種類(&self) -> 部品の種類<'static> {
        if self.アイコンだけか() && self.説明.is_some() {
            部品の種類::アイコンのボタン
        } else {
            部品の種類::ボタン
        }
    }

    /// 大きさを見積もるときに置く文字。文字も説明も無いアイコンだけの部品は、アイコンを描かず「?」だけを置くので、「?」を返す。
    pub(super) fn 見積もりの文字(&self) -> &'a str {
        if self.説明の無いアイコンだけか() {
            "?"
        } else {
            self.表示文字列
        }
    }

    /// 大きさを見積もるときに置く絵。文字も説明も無いアイコンだけの部品は、絵を描かないので、無しを返す。
    pub(super) fn 見積もりの絵(&self) -> Option<前の絵Kind> {
        self.前の絵
            .clone()
            .filter(|_| !self.説明の無いアイコンだけか())
    }

    /// 説明を、読み上げの名前にし、ポインタが乗ったときに出す。文字を持たない部品は、egui が名前の無いボタンとして出すためである。
    /// egui の `on_hover_text`(押せるときだけ出る)と `on_disabled_hover_text`(押せないときだけ出る)を両方呼ぶので、
    /// どちらの状態でも読める。説明を持たない部品(文字つきの部品)には何もしない。
    pub(super) fn 説明を付ける(&self, 反応: egui::Response) -> egui::Response {
        let Some(文) = self.説明 else {
            return 反応;
        };
        読み上げの名前::新規(文).反応へ付ける(&反応, egui::WidgetType::Button);
        反応
            .on_hover_text(文.to_string())
            .on_disabled_hover_text(文.to_string())
    }

    /// 文字と前の絵を組んだ egui のボタンの土台と、前のアイコンを描けなかった理由を返す。
    /// 文字は、装飾(文字サイズ・文字色・飾り)を当てて作る。絵の一辺は `前のアイコンの一辺指定`、無ければ装飾の文字サイズで、装飾に文字色があれば、文字とアイコンをその色で塗る。
    /// 文字色が無ければ、アイコンの色は、状態に応じた文字の色に従う。画像は塗らない。選ばれている間のテーマの文字色などは、呼び出す側が装飾の文字色へ入れて渡す。
    /// アイコンを描けず文字も空の部品は、押す場所が見えなくならないよう失敗の印の「?」を出す。
    pub(super) fn 土台を組む(
        &self,
        ui: &egui::Ui,
        装飾: &スタイル,
    ) -> (egui::Button<'static>, Option<前のアイコンの描画Error>) {
        let Some(絵) = &self.前の絵 else {
            return (
                egui::Button::new(装飾.文字へ適用する(egui::RichText::new(self.表示文字列))),
                None,
            );
        };
        let (画像, 描けなかった理由) =
            if self.説明の無いアイコンだけか() {
                (None, Some(前のアイコンの描画Error::説明の無いアイコンだけのボタン))
            } else {
                let 一辺 = self
                    .前のアイコンの一辺指定
                    .unwrap_or_else(|| 一辺の大きさ(ui, 装飾));
                絵.画像を組む(ui, 装飾, 一辺)
            };
        let 置く文字 = (!self.表示文字列.is_empty() || 画像.is_none()).then(|| {
            let 文字 = if self.表示文字列.is_empty() {
                "?"
            } else {
                self.表示文字列
            };
            装飾.文字へ適用する(egui::RichText::new(文字)).into()
        });
        let 土台 = egui::Button::opt_image_and_text(画像, 置く文字)
            .image_tint_follows_text_color(絵.状態の文字の色で塗るか(装飾));
        (土台, 描けなかった理由)
    }
}
