//! ボタン。押されたら応答の値を発行する。処理そのものは持たない（lib.rs 方針2）。

use crate::icon::{アイコン, アイコンの不正};
use crate::measure::論理画素;
use crate::style::スタイル;
use crate::tree::display::icon::{アイコンの色, 一辺の大きさ, 画像を組む};
use crate::部品の描き手の差し替え::{
    取った場所, 指定された面, 見た目を変えて描く, 部品の状態, 部品の種類, 部品の面を消す,
};

/// ボタン型とは、押されると応答を発する部品の記述のことである。
pub struct ボタン型<M> {
    表示文字列: String,
    応答: M,
    装飾値: スタイル,
    有効指定: bool,
    最小幅指定: Option<論理画素>,
    小さい指定: bool,
    枠なし指定: bool,
    写す文字列: Option<String>,
    前のアイコン: Option<アイコン>,
    強調色の上: bool,
}

impl<M> ボタン型<M> {
    pub(crate) fn 新規(表示文字列: String, 応答: M) -> Self {
        Self {
            表示文字列,
            応答,
            装飾値: スタイル::無指定,
            有効指定: true,
            最小幅指定: None,
            小さい指定: false,
            枠なし指定: false,
            写す文字列: None,
            前のアイコン: None,
            強調色の上: false,
        }
    }

    /// 有効・無効を指定する。false の間は淡色になり押せない。値はこのフレームの判定を渡す。
    pub fn 有効(mut self, 有効: bool) -> Self {
        self.有効指定 = 有効;
        self
    }

    /// 装飾を適用する。装飾は名前付き定数として構造の外で定義する（lib.rs 方針3）。
    /// 使う項目は文字系・背景色（面の塗り）・ボタンの内余白である。
    pub fn 装飾(mut self, 指定: スタイル) -> Self {
        self.装飾値 = 指定;
        self
    }

    /// ボタンの幅の下限を指定する。
    pub fn 最小幅(mut self, 幅: 論理画素) -> Self {
        self.最小幅指定 = Some(幅);
        self
    }

    /// 文字の周りの余白を詰めた小さなボタンにする。
    pub fn 小さい(mut self) -> Self {
        self.小さい指定 = true;
        self
    }

    /// 押されたときに、指定の文字列をクリップボードへ写す。応答も通常どおり発する（写したことの通知などに使う）。
    /// 写す先への書き込みは描画の中で egui の出力へ積まれるだけで、利用する側の状態は書き換えない。
    pub fn 押したらクリップボードへ写す(
        mut self, 文字列: impl Into<String>
    ) -> Self {
        self.写す文字列 = Some(文字列.into());
        self
    }

    /// 文字の前にアイコンを置く。文字が空なら、アイコンだけのボタンになる。アイコンの大きさはスタイルの文字サイズ（既定は本文の文字の大きさ）で、
    /// 色は、装飾の文字色があればそれ、無ければボタンの文字の色（ホバー・押下で変わる）である。
    pub fn 前にアイコン(mut self, アイコン: &アイコン) -> Self {
        self.前のアイコン = Some(*アイコン);
        self
    }

    /// 強調色の地の上に置くボタンにする。文字とアイコンの色が、テーマが決めた強調色の上の文字色になる（決まっていなければ強い文字色）。
    /// 地の色（`背景色`）は装飾で指定する。装飾の文字色を指定していれば、そちらが優先される。
    pub fn 強調色の上に置く(mut self) -> Self {
        self.強調色の上 = true;
        self
    }

    /// 面の塗りと枠線を消し、文字だけのボタンにする。
    pub fn 枠なし(mut self) -> Self {
        self.枠なし指定 = true;
        self
    }
}

impl<M: Clone> ボタン型<M> {
    /// ボタンを描く。部品の描き手が当たっていれば、egui の地と枠を消してボタンを置き、描き手の図形を文字より先に描く。
    /// `枠なし` のボタンは、描き手を呼ばず egui が描く。
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 場所 = if self.枠なし指定 {
            None
        } else {
            取った場所::取る(ui)
        };
        let 反応 = self.置く(ui, 場所.is_some(), 発行した応答);
        if let Some(場所) = 場所 {
            場所.図形を入れる(
                self.描き手へ渡す種類(),
                反応.rect,
                部品の状態::from反応(&反応, false),
                指定された面::スタイルから作る(&self.装飾値, ui.visuals()),
            );
        }
        反応
    }

    /// egui のボタンを置き、押されたら応答を発行する。`描き手に任せる` が真なら、egui の地と枠を消し、スタイルの背景色・枠線・角丸・ホバーの背景色は
    /// egui へ渡さない（描き手が `指定された面` で読む）。余白と大きさは変えない。連結したボタンの項目も、この関数で置く。
    pub(super) fn 置く(
        &self,
        ui: &mut egui::Ui,
        描き手に任せる: bool,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let (mut 部品, アイコンの不正) = self.部品を組む(ui);
        部品 = 部品.frame(!self.枠なし指定);
        if let Some(色) = self.装飾値.ボタンの直接の背景色()
            && !描き手に任せる
        {
            部品 = 部品.fill(色);
        }
        if let Some(幅) = self.最小幅指定 {
            部品 = 部品.min_size(egui::vec2(幅.eguiへ渡す値(), 0.0));
        }
        if self.小さい指定 {
            部品 = 部品.small();
        }
        let mut 反応 = if 描き手に任せる {
            self.描き手の下で描く(ui, 部品)
        } else {
            self.装飾値.ボタンの様式を当てて描く(
                ui,
                |内側| 内側.add_enabled(self.有効指定, 部品),
            )
        };
        if let Some(不正) = アイコンの不正 {
            反応 = 反応.on_hover_text(不正.to_string());
        }
        if 反応.clicked() {
            if let Some(文字列) = &self.写す文字列 {
                ui.ctx().copy_text(文字列.clone());
            }
            発行した応答.push(self.応答.clone());
        }
        反応
    }

    /// 描き手を呼ぶときの描き方。egui の地と枠を消した見た目でボタンを置く。内余白だけはスタイルのとおりに当てる。
    fn 描き手の下で描く(
        &self,
        ui: &mut egui::Ui,
        部品: egui::Button<'static>,
    ) -> egui::Response {
        let 余白だけのスタイル = スタイル {
            背景色: None,
            ホバーの背景色: None,
            ..self.装飾値
        };
        余白だけのスタイル.ボタンの様式を当てて描く(ui, |内側| {
            見た目を変えて描く(内側, 部品の面を消す, |u| {
                u.add_enabled(self.有効指定, 部品)
            })
        })
    }

    // 描き手へ渡す種類。文字を持たずアイコンだけを持つボタンはアイコンのボタン、それ以外はボタンである。
    fn 描き手へ渡す種類(&self) -> 部品の種類<'static> {
        if self.表示文字列.is_empty() && self.前のアイコン.is_some() {
            部品の種類::アイコンのボタン
        } else {
            部品の種類::ボタン
        }
    }

    /// 文字とアイコンを組んだ egui のボタンを返す。アイコンを描けなかったときは、アイコン無しのボタンと、ホバーで見せる理由を返す。
    /// アイコンを描けず文字も空のボタンは、押す場所が見えなくならないよう「?」を出す。
    fn 部品を組む(
        &self,
        ui: &egui::Ui,
    ) -> (egui::Button<'static>, Option<アイコンの不正>) {
        let 文字色 = self.文字の色指定(ui);
        let 装飾 = match 文字色 {
            Some(色) => スタイル {
                文字色: Some(色),
                ..self.装飾値
            },
            None => self.装飾値,
        };
        let 文字 = 装飾.文字へ適用する(egui::RichText::new(self.表示文字列.clone()));
        let Some(アイコン) = self.前のアイコン else {
            return (egui::Button::new(文字), None);
        };
        let 大きさ = 一辺の大きさ(ui, &self.装飾値);
        let (画像, 不正) = match アイコン.テクスチャを得る(ui.ctx(), 大きさ) {
            Ok(参照) => {
                let 画像 = 画像を組む(参照.into(), 大きさ);
                (
                    Some(match 文字色 {
                        Some(色) => 画像.tint(色),
                        None => 画像,
                    }),
                    None,
                )
            }
            Err(不正) => (None, Some(不正)),
        };
        let 文字の有無 = (!self.表示文字列.is_empty() || 画像.is_none()).then(|| {
            if self.表示文字列.is_empty() {
                装飾.文字へ適用する(egui::RichText::new("?")).into()
            } else {
                文字.into()
            }
        });
        let 部品 = egui::Button::opt_image_and_text(画像, 文字の有無)
            .image_tint_follows_text_color(文字色.is_none());
        (部品, 不正)
    }

    /// 文字とアイコンを固定の色で塗る指定。装飾の文字色か、強調色の上に置く指定から決まる。どちらも無ければ None（状態に応じた既定の色）。
    fn 文字の色指定(&self, ui: &egui::Ui) -> Option<egui::Color32> {
        (self.装飾値.文字色.is_some() || self.強調色の上)
            .then(|| アイコンの色(ui, &self.装飾値, self.強調色の上))
    }
}

impl<M> ボタン型<M> {
    /// 応答型を別の型へ写す。ノードの `写す` から呼ばれる。
    pub(crate) fn 写す<N>(self, 応答を変換する: &dyn Fn(M) -> N) -> ボタン型<N> {
        ボタン型 {
            表示文字列: self.表示文字列,
            応答: 応答を変換する(self.応答),
            装飾値: self.装飾値,
            有効指定: self.有効指定,
            最小幅指定: self.最小幅指定,
            小さい指定: self.小さい指定,
            枠なし指定: self.枠なし指定,
            写す文字列: self.写す文字列,
            前のアイコン: self.前のアイコン,
            強調色の上: self.強調色の上,
        }
    }
}
