//! 大きさを見積もる材料。見積もりに使える、読むことだけができる値を描く Ui から作り、副作用を型で止める。
//! `egui::Ui` も `egui::Context` も外へ見せないので、見積もりの中では、部品を置く・入力を読む・応答を積む・egui の記憶へ書く・識別子を割り当てることを書けない。
//! egui の記憶へ書くのは、アイコンの SVG の元の寸法を覚える私有のメソッド(`アイコンの元の寸法`)だけであり、中身だけで決まる値なので、答えと描く振る舞いを変えない。

use std::sync::Arc;

use crate::icon::{SVGの元の寸法, アイコン, アイコンの不正};
use crate::measure::{上下左右の余白, 縦横の論理画素, 論理画素, 長さの上限};
use crate::style::{calc文脈で書体の物理画素へ丸めた1行の高さ, スタイル};
use crate::tree::文字の折り返し方Kind;
use crate::部品の描き手の差し替え::{部品の置き方, 部品の描き手, 部品の種類, 適用中の描き手};

/// 大きさを見積もる材料とは、描く Ui から作る、読むことだけができる値のことであり、
/// スタイル(間隔・内余白・押せる部品の最小の高さ・文字の折り返し方の既定)・部品の描き手が返す値・文字の大きさを計算するメソッドだけを外へ見せる。
/// 見積もりは、同じ条件で描いたときの大きさと一致させる。同じ条件とは、同じノードの値・同じスタイルと部品の描き手・置ける範囲の幅の上限と同じ最大の幅の Ui のことである。
/// 許す差は物理画素1つ分(論理画素で 1 ÷ 表示倍率)であり、一致しない部品は見積もりを返さず `見積もれない` を返す。
pub struct 大きさを見積もる材料 {
    eguiの本体: egui::Context,
    eguiのスタイル: Arc<egui::Style>,
    部品の間隔: 縦横の論理画素,
    ボタンの内余白: 縦横の論理画素,
    押せる部品の最小の高さ: 論理画素,
    メニューの内余白: 上下左右の余白,
    文字の折り返し方の既定: egui::TextWrapMode,
    部品の描き手: Option<Arc<dyn 部品の描き手>>,
}

impl 大きさを見積もる材料 {
    /// 描く Ui から材料を作る。Ui の読むだけの値を写し取り、Ui は持たない。
    pub fn from描くui(ui: &egui::Ui) -> Self {
        let 間隔 = ui.spacing();
        Self {
            eguiの本体: ui.ctx().clone(),
            eguiのスタイル: Arc::clone(ui.style()),
            部品の間隔: 縦横の論理画素::eguiの大きさから作る(間隔.item_spacing),
            ボタンの内余白: 縦横の論理画素::eguiの大きさから作る(間隔.button_padding),
            押せる部品の最小の高さ: 論理画素::生成する(間隔.interact_size.y),
            メニューの内余白: 上下左右の余白::eguiの余白から作る(間隔.menu_margin),
            文字の折り返し方の既定: ui.wrap_mode(),
            部品の描き手: 適用中の描き手::read描き手(ui.ctx()),
        }
    }

    /// 子を描くあいだだけ部品の描き手を置き換える付け足し(`部品の描き手を当てる`)の子を見積もるための、描き手だけを置き換えた材料。
    /// 描くときの置き換えと同じく、None を渡すと描き手が当たっていない材料になる。ほかの値は、元の材料と同じである。
    pub(crate) fn 描き手を置き換えた材料(
        &self,
        描き手: Option<Arc<dyn 部品の描き手>>,
    ) -> Self {
        Self {
            eguiの本体: self.eguiの本体.clone(),
            eguiのスタイル: Arc::clone(&self.eguiのスタイル),
            部品の間隔: self.部品の間隔,
            ボタンの内余白: self.ボタンの内余白,
            押せる部品の最小の高さ: self.押せる部品の最小の高さ,
            メニューの内余白: self.メニューの内余白,
            文字の折り返し方の既定: self.文字の折り返し方の既定,
            部品の描き手: 描き手,
        }
    }

    /// 装飾が部品の間隔を置き換えた容器の中で描かれる子のための、部品の間隔だけを置き換えた材料。
    /// 描くときに容器の内側の Ui の間隔(egui の `item_spacing`)を置き換えるのと同じく、材料の間隔と egui のスタイルの間隔の両方を置き換える。
    pub(crate) fn 間隔を置き換えた材料(&self, 間隔: 縦横の論理画素) -> Self {
        let mut スタイル = Arc::clone(&self.eguiのスタイル);
        Arc::make_mut(&mut スタイル).spacing.item_spacing = 間隔.eguiへ渡す値();
        Self {
            eguiのスタイル: スタイル,
            部品の間隔: 間隔,
            ..self.描き手を置き換えた材料(self.部品の描き手.clone())
        }
    }

    /// 並べ方(egui の配置)の Ui の中で描かれる子のための材料。スタイルが文字の折り返し方を指定していれば元の材料のまま、
    /// 指定していなければ、egui の規則(縦か折り返す横の並びなら折り返す、折り返さない横の並びなら折り返さない)で、文字の折り返し方の既定を決め直す。
    pub(crate) fn to並びの中の材料(&self, 配置: egui::Layout) -> Self {
        let 折り返し方 = match self.eguiのスタイル.wrap_mode {
            Some(指定) => 指定,
            None if 配置.is_vertical() || (配置.is_horizontal() && 配置.main_wrap()) => {
                egui::TextWrapMode::Wrap
            }
            None => egui::TextWrapMode::Extend,
        };
        Self {
            文字の折り返し方の既定: 折り返し方,
            ..self.描き手を置き換えた材料(self.部品の描き手.clone())
        }
    }

    /// 本文の書体の大きさ。アイコンの1辺の既定の大きさである。
    pub(crate) fn 本文の文字の大きさ(&self) -> 論理画素 {
        論理画素::生成する(egui::TextStyle::Body.resolve(&self.eguiのスタイル).size)
    }

    /// 画像と文字の間に空ける間隔(egui の `icon_spacing`)。
    pub(crate) fn 画像と文字の間隔(&self) -> 論理画素 {
        論理画素::生成する(self.eguiのスタイル.spacing.icon_spacing)
    }

    /// 論理の大きさの正方形へ収めて描いたアイコンの大きさを、テクスチャを作らずに求める。画面の拡大率は、描くときと同じく本体から読む。SVG が読めなければ、その理由を返す。
    pub(crate) fn アイコンの寸法を求める(
        &self,
        アイコン: &アイコン,
        大きさ: 論理画素,
    ) -> Result<縦横の論理画素, アイコンの不正> {
        Ok(self.アイコンの元の寸法(アイコン)?.収めた論理の大きさ(大きさ, self.eguiの本体.pixels_per_point()))
    }

    // アイコンの SVG の元の寸法。アイコンごとに1回だけ SVG を読んで求め、egui の本体の一時記憶に覚える(読めなかった結果も覚える)。
    // 鍵はアイコン(本文の静的な文字列)だけ、値は本文から一通りに決まる元の寸法なので、覚えたかどうかで見積もりの答えも描く振る舞いも変わらない。
    // 見積もりの中で egui の記憶へ書くのは、ここだけである(契約1の不変条件1が許す、中身だけで決まる値の覚え)。
    fn アイコンの元の寸法(&self, アイコン: &アイコン) -> Result<SVGの元の寸法, アイコンの不正> {
        let 識別子 = egui::Id::new(("SVGの元の寸法", *アイコン));
        let 覚えた = self.eguiの本体.data(|記憶| {
            記憶.get_temp::<Result<SVGの元の寸法, アイコンの不正>>(識別子)
        });
        if let Some(覚えた) = 覚えた {
            return 覚えた;
        }
        let 求めた = アイコン.read元の寸法();
        self.eguiの本体.data_mut(|記憶| 記憶.insert_temp(識別子, 求めた.clone()));
        求めた
    }

    /// 隣り合う部品の間に空ける、横と縦の間隔。
    pub fn 部品の間隔(&self) -> 縦横の論理画素 {
        self.部品の間隔
    }

    /// ボタンの文字と縁の間の、横と縦の余白。スタイルの `ボタンの内余白` を当てる前の、描く Ui の既定の値である。
    pub fn ボタンの内余白(&self) -> 縦横の論理画素 {
        self.ボタンの内余白
    }

    /// 押せる部品の最小の高さ。
    pub fn 押せる部品の最小の高さ(&self) -> 論理画素 {
        self.押せる部品の最小の高さ
    }

    /// メニューと落とし先の枠の既定の内余白。
    pub fn メニューの内余白(&self) -> 上下左右の余白 {
        self.メニューの内余白
    }

    /// 文字の折り返し方の既定。選択肢 `外のUiの折り返し方に従う` を解く値であり、描くときに egui の `wrap_mode` を読むのと同じ値である。
    /// `外のUiの折り返し方に従う` を返すことはない。
    pub fn 文字の折り返し方の既定(&self) -> 文字の折り返し方Kind {
        文字の折り返し方Kind::eguiの折り返し方から作る(self.文字の折り返し方の既定)
    }

    /// 描く Ui のスタイル。間隔(`text_edit_width`・`slider_width`・`combo_width` など)と書体の表を読むために使う。読むだけの共有参照である。
    pub(crate) fn eguiのスタイル(&self) -> &egui::Style {
        &self.eguiのスタイル
    }

    /// 書体の行の高さ。描くときと同じ読み方(egui の `Fonts::row_height`)で求め、物理画素へは丸めない。
    pub(crate) fn calc書体の行の高さ(&self, 書体: &egui::FontId) -> 論理画素 {
        論理画素::生成する(self.eguiの本体.fonts(|文字の書体| 文字の書体.row_height(書体)))
    }

    /// 書体の行の高さを、描くときのボタンの文字と同じく物理画素へ丸めた高さ。数値入力のボタンの姿の高さの式が使う。
    pub(crate) fn calc書体の物理画素へ丸めた1行の高さ(&self, 書体: &egui::FontId) -> 論理画素 {
        calc文脈で書体の物理画素へ丸めた1行の高さ(&self.eguiの本体, 書体)
    }

    /// 描くときと同じ内余白の式へ通す、部品の置き方。描き手が当たっていれば描き手に任せ、当たっていなければ egui が描く置き方である。
    pub(crate) fn 部品の置き方(&self, 種類: 部品の種類<'static>) -> 部品の置き方<'_> {
        部品の置き方::from適用中の描き手(self.部品の描き手.as_deref(), 種類)
    }

    /// 当たっている部品の描き手が答える、部品の文字周りの縦の内余白。描き手が当たっていないか、答えない種類なら None を返す。
    pub fn 描き手の縦の内余白(&self, 種類: 部品の種類<'_>) -> Option<論理画素> {
        self.部品の描き手.as_ref().and_then(|描き手| 描き手.文字周りの縦の内余白(種類))
    }

    /// 当たっている部品の描き手が答える、部品の文字周りの横の内余白。部品の高さは、描き手の縦の内余白の答えから求めた高さを渡す。
    /// 描き手が当たっていないか、答えない種類なら None を返す。
    pub fn 描き手の横の内余白(
        &self,
        種類: 部品の種類<'_>,
        部品の高さ: 論理画素,
    ) -> Option<論理画素> {
        self.部品の描き手
            .as_ref()
            .and_then(|描き手| 描き手.文字周りの横の内余白(種類, 部品の高さ))
    }

    /// 文字表示と同じ書体の規則(装飾の文字サイズ・等幅などを当てた、本文の書体)で並べた文字の大きさを計算する。
    /// 折り返す幅は、文字を並べる幅の上限である。上限無しなら折り返さない幅で並べる。
    pub fn calc文字の大きさ(
        &self,
        文字: &str,
        装飾: &スタイル,
        折り返し方: 文字の折り返し方Kind,
        折り返す幅: 長さの上限,
    ) -> 縦横の論理画素 {
        self.calc並べた文字の大きさ(文字, 装飾, egui::TextStyle::Body, 折り返し方, 折り返す幅)
    }

    /// ボタンの文字と同じ書体の規則(装飾の文字サイズ・等幅などを当てた、ボタンの書体)で並べた文字の大きさを計算する。
    /// 折り返す幅は、文字を並べる幅の上限である。上限無しなら折り返さない幅で並べる。
    pub fn calcボタンの文字の大きさ(
        &self,
        文字: &str,
        装飾: &スタイル,
        折り返し方: 文字の折り返し方Kind,
        折り返す幅: 長さの上限,
    ) -> 縦横の論理画素 {
        self.calc並べた文字の大きさ(文字, 装飾, egui::TextStyle::Button, 折り返し方, 折り返す幅)
    }

    /// 数の欄の桁数を決める、物理画素1つ分の論理画素の長さ。egui の `InputState::aim_radius` と同じ値である。
    pub(crate) fn 物理画素1つの長さ(&self) -> 論理画素 {
        論理画素::生成する(1.0 / self.eguiの本体.pixels_per_point())
    }

    /// 複数行テキスト入力の文字を、egui の `TextEdit` と同じ組み方(`LayoutJob::simple`)で並べた大きさを計算する。
    /// 折り返す幅は、文字を並べる幅の上限である。
    pub(crate) fn calcテキスト入力の文字の大きさ(
        &self,
        文字: &str,
        書体: &egui::FontId,
        折り返す幅: 論理画素,
    ) -> 縦横の論理画素 {
        let 組み方 = egui::text::LayoutJob::simple(
            文字.to_owned(),
            書体.clone(),
            egui::Color32::PLACEHOLDER,
            折り返す幅.eguiへ渡す値(),
        );
        let 並べた文字 = self.eguiの本体.fonts(|書体の表| 書体の表.layout_job(組み方));
        縦横の論理画素::eguiの大きさから作る(並べた文字.size())
    }

    /// 書体の種類を指定して並べた文字の大きさを計算する。数値入力のように、`calc文字の大きさ` と `calcボタンの文字の大きさ` の書体と違う書体の文字に使う。
    /// 折り返す幅は、文字を並べる幅の上限である。上限無しなら折り返さない幅で並べる。
    pub(crate) fn calc書体の種類を指定した文字の大きさ(
        &self,
        文字: &str,
        装飾: &スタイル,
        基準の書体: egui::TextStyle,
        折り返し方: 文字の折り返し方Kind,
        折り返す幅: 長さの上限,
    ) -> 縦横の論理画素 {
        self.calc並べた文字の大きさ(文字, 装飾, 基準の書体, 折り返し方, 折り返す幅)
    }

    fn calc並べた文字の大きさ(
        &self,
        文字: &str,
        装飾: &スタイル,
        基準の書体: egui::TextStyle,
        折り返し方: 文字の折り返し方Kind,
        折り返す幅: 長さの上限,
    ) -> 縦横の論理画素 {
        let 飾った文字 = 装飾.文字へ適用する(egui::RichText::new(文字));
        let 部品の文字 = egui::WidgetText::from(飾った文字);
        let mut 組み方 = Arc::unwrap_or_clone(部品の文字.into_layout_job(
            &self.eguiのスタイル,
            egui::FontSelection::Style(基準の書体),
            egui::Align::LEFT,
        ));
        let 幅 = match 折り返す幅 {
            長さの上限::上限(長さ) => 長さ.eguiへ渡す値(),
            長さの上限::上限無し => f32::INFINITY,
        };
        match 折り返し方.to_egui().unwrap_or(self.文字の折り返し方の既定) {
            egui::TextWrapMode::Wrap => 組み方.wrap.max_width = 幅,
            egui::TextWrapMode::Truncate => {
                組み方.wrap.max_width = 幅;
                組み方.wrap.max_rows = 1;
                組み方.wrap.break_anywhere = true;
            }
            egui::TextWrapMode::Extend => 組み方.wrap.max_width = f32::INFINITY,
        }
        let 並べた文字 = self.eguiの本体.fonts(|書体| 書体.layout_job(組み方));
        縦横の論理画素::eguiの大きさから作る(並べた文字.size())
    }
}
