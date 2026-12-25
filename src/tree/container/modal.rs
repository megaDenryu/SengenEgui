//! @contract モーダルは、画面全体を薄く覆い、その上に子を置く。開閉は利用する側の状態で決める。閉じようとしたら `閉じたら` の応答を発するだけで、自分では閉じない。
//! @contract 本体は、浮かぶ物を置ける領域の中央に置く。題の行と固定する部品と中身の場所は、`モーダルの置き場所` が描く前に決め、ここは答えた矩形へ描く。
//! @contract 枠の余白は、部品の描き手が答え、答えなければ egui の `Frame::popup` の余白である。題の行も中身も、スクロールの切り取りも、その余白の内側に入る。

use std::rc::Rc;

#[path = "modal/モーダルの置き場所def.rs"]
mod モーダルの置き場所def;
#[path = "modal/出した回def.rs"]
mod 出した回def;
#[path = "modal/固定する部品def.rs"]
mod 固定する部品def;
#[path = "modal/題の行def.rs"]
mod 題の行def;
#[path = "modal/題の行の寸法def.rs"]
mod 題の行の寸法def;
pub use 出した回def::このウインドウにこの描画でモーダルを出したか;

use super::wrapping::置き直すので描き直しを求める;
use super::浮かぶ物置き場::浮かぶ物を置ける領域;
use crate::icon::アイコン;
use crate::layer::重なりの層;
use crate::measure::論理画素;
use crate::tree::display::文字表示型;
use crate::tree::{ノード, 子を順に描画する};
use crate::部品の描き手の差し替え::{ダイアログの描き手, 描かれた文字};
use モーダルの置き場所def::モーダルの置き場所;
use 出した回def::モーダルを出した回;
use 固定する部品def::{モーダルの固定する部品, 境の線を引く};
use 題の行def::モーダルの題の行;

/// @contract モーダル型とは、画面を覆って操作を独占する区画の記述のことである。
pub struct モーダル型<M> {
    識別子: String,
    開いている: bool,
    閉じたら指定: Option<M>,
    画面の端との間: Option<論理画素>,
    題名: Option<文字表示型>,
    閉じる印: Option<アイコン>,
    外を押すと閉じる: bool,
    固定する部品: Option<モーダルの固定する部品<M>>,
    子一覧: Vec<ノード<M>>,
}

impl<M> モーダル型<M> {
    pub(crate) fn 新規(
        識別子: String, 開いている: bool, 子一覧: Vec<ノード<M>>
    ) -> Self {
        Self {
            識別子,
            開いている,
            閉じたら指定: None,
            画面の端との間: None,
            題名: None,
            閉じる印: None,
            外を押すと閉じる: true,
            固定する部品: None,
            子一覧,
        }
    }

    /// @contract 外側を押す・Escape で閉じようとしたときと、題の行の閉じるボタンを押したときに発行する応答を設定する。閉じるボタンは、`題名` を指定したときだけ出る。
    pub fn 閉じたら(mut self, 応答: M) -> Self {
        self.閉じたら指定 = Some(応答);
        self
    }

    /// @contract 中身の上に題の行を置き、題名を左右の中央に、閉じるボタンを右上の角に置く。題の行は、中身がスクロールしても動かない。
    /// 枠の幅は、題名の左右に閉じるボタンの幅を空けた幅以上になる。置ける幅に入りきらない題名は、文字表示の折り返し方に従う。`折り返さない` を選んだ題名の、入りきらない分は切り取られる。
    /// 部品の描き手が当たっていれば、題名の文字の矩形と色を、ダイアログの文字として描き手へ渡す。
    ///
    /// @rejected 任意の部品を題名に受けること。描く前に大きさの分からない部品が入りうるので、前の回に描いた大きさを覚えて置くことになる。
    pub fn 題名(mut self, 題名: 文字表示型) -> Self {
        self.題名 = Some(題名);
        self
    }

    /// @purpose 覆いの外側を押しても、閉じたら の応答を発行しない。Escape と閉じるボタンでは発行する。
    /// 打った文字や選んだ項目を、押し間違いで失わせたくないモーダル(ファイルを選ぶ画面など)に使う。
    pub fn 外を押しても閉じない(mut self) -> Self {
        self.外を押すと閉じる = false;
        self
    }

    /// @contract 題の行の閉じるボタンを、「×」の字の代わりに、アイコンだけのボタンで描く。説明は「閉じる」である。
    pub fn 閉じる印にアイコンを使う(mut self, アイコン: &アイコン) -> Self {
        self.閉じる印 = Some(*アイコン);
        self
    }

    /// @contract 題の行と中身の間に、中身がスクロールしても動かない部品を置き、中身との境に線を引く。
    /// キーボードと読み上げの順は、中身より前になる。部品は置ける幅に収め、縮まない部品が幅を超える分は切り取る。
    pub fn 中身の上に固定する(mut self, 部品: impl Into<ノード<M>>) -> Self {
        self.固定する部品 = Some(モーダルの固定する部品::from部品(部品.into()));
        self
    }

    /// @contract モーダルの枠を、浮かぶ物を置ける領域の4辺から指定の間隔を空けた範囲に収める。中身の文字は、その範囲の幅で折り返す。
    /// 範囲に入りきらない中身は、題の行と固定する部品を残して縦にスクロールする。折り返せない部品が範囲の幅を超えるときは、横にもスクロールする。
    pub fn 画面に収める(mut self, 画面の端との間: 論理画素) -> Self {
        self.画面の端との間 = Some(画面の端との間);
        self
    }
}

impl<M: Clone> モーダル型<M> {
    /// @contract 描き手の図形は、覆いより上で、中身より下に描かれる。
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        if !self.開いている {
            return ui.response();
        }
        let 本体 = ui.ctx();
        モーダルを出した回::書き留める(本体);
        let ダイアログ = ダイアログの描き手::readモーダルの描き手(ui);
        let 識別子 = egui::Id::new(&self.識別子);
        let 領域 = 浮かぶ物を置ける領域::from残りの範囲(本体);
        let 置ける大きさ =
            self.calc題の行と中身を置ける大きさ(領域, ダイアログ.枠の余白());
        let モーダル = ダイアログ.モーダルへ当てる(
            egui::Modal::new(識別子).area(領域の中央に置く面(識別子, 領域.中央())),
        );
        let 前の回の枠の大きさ = read覚えた枠の大きさ(本体, 識別子);
        let 結果 = モーダル.show(本体, |内側| {
            let 場所 = ダイアログ.場所を取る(内側);
            let 題名 = self.題の行と中身を描く(内側, 置ける大きさ, 発行した応答);
            (場所, 内側.min_rect(), 題名)
        });
        // @external egui は、前の回の枠の大きさから中央の位置を決め、大きさが変わっても描き直しを求めない。
        if read覚えた枠の大きさ(本体, 識別子) != 前の回の枠の大きさ {
            置き直すので描き直しを求める(本体);
        }
        let 閉じようとしたか =
            結果.should_close() && (self.外を押すと閉じる || !結果.backdrop_response.clicked());
        let (場所, 中身の矩形, 題名) = 結果.inner;
        ダイアログ.モーダルの図形を入れる(場所, 中身の矩形, 題名);
        if 閉じようとしたか && let Some(応答) = &self.閉じたら指定 {
            発行した応答.push(応答.clone());
        }
        結果.response
    }

    fn calc題の行と中身を置ける大きさ(
        &self,
        領域: 浮かぶ物を置ける領域,
        枠の余白: egui::Vec2,
    ) -> egui::Vec2 {
        let 端との間 = self.画面の端との間.map_or(0.0, |間| 間.eguiへ渡す値());
        (領域.矩形().size() - egui::Vec2::splat(2.0 * 端との間) - 枠の余白).max(egui::Vec2::ZERO)
    }

    /// @contract 中身を描いてから題の行を描き、描いた題名の矩形と色を返す。題名が無ければ None である。
    fn 題の行と中身を描く(
        &self,
        内側: &mut egui::Ui,
        置ける大きさ: egui::Vec2,
        発行した応答: &mut Vec<M>,
    ) -> Option<描かれた文字> {
        let 題の行 = self.題名.as_ref().map(|題名| {
            モーダルの題の行::from題名と閉じ方(
                題名,
                self.閉じたら指定.as_ref(),
                self.閉じる印.as_ref(),
            )
        });
        let 範囲 = match self.画面の端との間 {
            Some(_) => egui::Rect::from_min_size(内側.max_rect().min, 置ける大きさ),
            None => 内側.max_rect(),
        };
        // @coupled スクロールの切り取りは、中身の矩形より `clip_rect_margin` だけ外まで描く。間をそれより狭くすると、送られた行が題の行と境の線に重なる。
        let 部品の間 = 内側
            .spacing()
            .item_spacing
            .y
            .max(内側.visuals().clip_rect_margin);
        let 置き場所 = モーダルの置き場所::from範囲と題の行と間(
            範囲,
            題の行
                .as_ref()
                .map(|題の行| 題の行.calc寸法(内側, 置ける大きさ.x)),
            部品の間,
        );
        let 置き場所 = match &self.固定する部品 {
            Some(固定する部品) => {
                let 矩形 = 置き場所.固定する部品を置ける矩形();
                置き場所.with固定した部品(固定する部品.描く(内側, 矩形, 発行した応答))
            }
            None => 置き場所,
        };
        let 中身の幅 = self.中身を描く(内側, &置き場所, 発行した応答);
        if let Some((横, 縦の位置)) = 置き場所.calc境の線(中身の幅) {
            境の線を引く(内側, 横, 縦の位置);
        }
        題の行
            .zip(置き場所.calc題の行の矩形(中身の幅))
            .map(|(題の行, 矩形)| 題の行.描く(内側, &矩形, 発行した応答))
    }

    /// @contract 中身を、置き場所が答えた矩形へ描き、描いた幅を返す。画面に収める指定があれば、その矩形で切り取ってスクロールさせる。
    fn 中身を描く(
        &self,
        内側: &mut egui::Ui,
        置き場所: &モーダルの置き場所,
        発行した応答: &mut Vec<M>,
    ) -> f32 {
        let 矩形 = 置き場所.中身の矩形();
        let 中身の欄 = egui::UiBuilder::new().max_rect(矩形);
        内側
            .scope_builder(中身の欄, |中身| {
                中身.set_min_width(置き場所.中身の最小の幅());
                match self.画面の端との間 {
                    None => 子を順に描画する(&self.子一覧, 中身, 発行した応答),
                    Some(_) => {
                        // @external 最小の大きさを0にしないと、egui は狭い矩形でも64論理画素まで領域を広げ、枠が範囲を超える。
                        egui::ScrollArea::both()
                            .id_salt(format!("{}の中身", self.識別子))
                            .max_width(矩形.width())
                            .max_height(矩形.height())
                            .min_scrolled_width(0.0)
                            .min_scrolled_height(0.0)
                            .auto_shrink([true, true])
                            .show(中身, |中身| {
                                // @external egui は、縦の棒が出る途中で中身の幅を端数にし、丸めの差だけ範囲を超えた中身にも横の棒を出す。幅いっぱいの部品が範囲を超えないよう、幅を整数へ切り下げる。
                                中身.set_max_width(中身.available_width().floor());
                                子を順に描画する(&self.子一覧, 中身, 発行した応答)
                            });
                    }
                }
                中身.min_rect().width()
            })
            .inner
    }
}

fn read覚えた枠の大きさ(
    eguiの本体: &egui::Context,
    識別子: egui::Id,
) -> Option<egui::Vec2> {
    egui::AreaState::load(eguiの本体, 識別子).and_then(|面| 面.size)
}

// @coupled egui の `Modal` の既定の面から置き場所だけを替える。egui を上げるときは、既定の面の指定と突き合わせる。
fn 領域の中央に置く面(識別子: egui::Id, 中央: egui::Pos2) -> egui::Area {
    egui::Area::new(識別子)
        .kind(egui::UiKind::Modal)
        .sense(egui::Sense::hover())
        .pivot(egui::Align2::CENTER_CENTER)
        .fixed_pos(中央)
        .order(重なりの層::開いたメニューとモーダル.eguiへ渡す順位())
        .interactable(true)
}

impl<M: 'static> モーダル型<M> {
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> モーダル型<N> {
        モーダル型 {
            識別子: self.識別子,
            開いている: self.開いている,
            閉じたら指定: self.閉じたら指定.map(&*応答を変換する),
            画面の端との間: self.画面の端との間,
            題名: self.題名,
            閉じる印: self.閉じる印,
            外を押すと閉じる: self.外を押すと閉じる,
            固定する部品: self
                .固定する部品
                .map(|部品| 部品.写す(&応答を変換する)),
            子一覧: crate::tree::map::子一覧を写す(self.子一覧, &応答を変換する),
        }
    }
}
