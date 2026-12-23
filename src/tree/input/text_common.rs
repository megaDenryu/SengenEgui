//! 一行と複数行のテキスト入力に共通する部分。値・応答の作り方・幅・案内文・確定時のみ発行を持つ。
//!
//! 既定は毎キー発行で、描画後に状態へ適用されれば次のフレームで値がつながる。
//! IME変換や高価な適用処理と相性が悪い場面では `確定時のみ発行` を使う。
//! 確定時のみ発行では編集中の下書きを egui の一時記憶に置き、
//! フォーカスが外れた（Enterを含む）ときだけ応答を発行する。Escape でフォーカスが外れたときは
//! 取り消しとして下書きを捨て、値の応答を発行しない。値が変わらないまま外れたときも、値の応答は発行しない。
//! この2つのときは、取り消したら の応答を指定していれば、それを1回発行する。
//! 欄に焦点が入ったフレームには、焦点が入ったら の応答を指定していれば、それを1回発行する。発行の様式（毎キー・確定時のみ）に関わらず、どちらでも同じである。
//! 下書きの寿命は `draft` が決める。
//! 欄が現れたフレームで焦点を持たせる指定は、`現れたときの焦点def` が担う。
//! 範囲選択の地は、テーマが決めた色へ差し替えて描く（`選ばれた項目と範囲選択の色` 参照）。

mod draft;
mod width;
#[path = "text_common/大きさを見積もる.rs"]
mod 大きさを見積もる;
#[path = "text_common/文字入力の枠線を固定に合わせて描く.rs"]
mod 文字入力の枠線を固定に合わせて描く;
#[path = "text_common/欄の組み方def.rs"]
mod 欄の組み方def;
#[path = "text_common/現れたときの焦点def.rs"]
mod 現れたときの焦点def;

use std::rc::Rc;

use crate::measure::{上下左右の余白, 論理画素};
use crate::style::スタイル;
use crate::theme::選ばれた項目と範囲選択の色;
use crate::tree::typing_parts::文字を打つ部品の集まり;
use crate::tree::読み上げの名前def::読み上げの名前;
use crate::部品の描き手の差し替え::{
    取った場所, 指定された面, 部品の種類
};
use draft::下書きの置き場;
use width::入力欄の幅;
use 文字入力の枠線を固定に合わせて描く::文字入力の枠線を固定に合わせて描く;
use 現れたときの焦点def::現れたときの焦点;

pub(super) use 欄の組み方def::欄の組み方;

pub(super) struct テキスト入力の共通<M> {
    値: String,
    新しい値から応答を作る: Box<dyn Fn(String) -> M>,
    幅: 入力欄の幅,
    案内文指定: Option<String>,
    確定時識別子: Option<String>,
    装飾値: スタイル,
    読み上げの名前指定: Option<String>,
    現れたときに焦点を持つか: bool,
    取り消したら応答: Option<M>,
    焦点が入ったら応答: Option<M>,
    打ちかけの装飾: Option<スタイル>,
}

impl<M> テキスト入力の共通<M> {
    pub(super) fn 新規(
        値: String, 新しい値から応答を作る: Box<dyn Fn(String) -> M>
    ) -> Self {
        Self {
            値,
            新しい値から応答を作る,
            幅: 入力欄の幅::default(),
            案内文指定: None,
            確定時識別子: None,
            装飾値: スタイル::無指定,
            読み上げの名前指定: None,
            現れたときに焦点を持つか: false,
            取り消したら応答: None,
            焦点が入ったら応答: None,
            打ちかけの装飾: None,
        }
    }

    pub(super) fn 現れたときに焦点を持つ指定にする(&mut self) {
        self.現れたときに焦点を持つか = true;
    }

    pub(super) fn 取り消したら応答を指定する(&mut self, 応答: M) {
        self.取り消したら応答 = Some(応答);
    }

    pub(super) fn 焦点が入ったら応答を指定する(&mut self, 応答: M) {
        self.焦点が入ったら応答 = Some(応答);
    }

    pub(super) fn 打ちかけの間の装飾を指定する(&mut self, 装飾: スタイル) {
        self.打ちかけの装飾 = Some(装飾);
    }

    pub(super) fn 装飾を指定する(&mut self, 装飾: スタイル) {
        self.装飾値 = 装飾;
    }

    pub(super) fn 幅を指定する(&mut self, 幅: 論理画素) {
        self.幅.幅を指定する(幅);
    }

    pub(super) fn 使える幅いっぱいにする(&mut self) {
        self.幅.使える幅いっぱいにする();
    }

    pub(super) fn 幅の下限を指定する(&mut self, 下限: 論理画素) {
        self.幅.下限を指定する(下限);
    }

    pub(super) fn 案内文を指定する(&mut self, 案内: String) {
        self.案内文指定 = Some(案内);
    }

    pub(super) fn 読み上げの名前を指定する(&mut self, 名前: String) {
        self.読み上げの名前指定 = Some(名前);
    }

    /// 画面の読み上げの道具へ出す名前。指定が無ければ案内文を使い、案内文も無ければ名前を出さない。
    fn 読み上げの名前(&self) -> Option<読み上げの名前> {
        self.読み上げの名前指定
            .as_ref()
            .or(self.案内文指定.as_ref())
            .map(|名前| 読み上げの名前::新規(名前.clone()))
    }

    pub(super) fn 確定時識別子を指定する(&mut self, 識別子: String) {
        self.確定時識別子 = Some(識別子);
    }

    /// 幅と案内文を egui の部品へ写す。一行・複数行それぞれの固有の指定は呼び出し側が先に写す。
    /// 描き手に任せるときは、egui の枠を消し（余白は残る）、背景色の指定は egui へ渡さない（描き手が `指定された面` で読む）。
    /// 内余白は、描き手の答えを当てた値を呼び出し側が求めて渡す。
    fn 共通の指定を適用する<'a>(
        &self,
        部品: egui::TextEdit<'a>,
        描き手に任せるか: bool,
        内余白: 上下左右の余白,
        見た目: &egui::Visuals,
    ) -> egui::TextEdit<'a> {
        let 装飾 = if 描き手に任せるか {
            self.装飾値.with背景色なし()
        } else {
            self.装飾値
        };
        let mut 部品 =
            装飾.テキスト入力へ重ねる(self.幅.部品へ写す(部品, 内余白), 見た目);
        if 描き手に任せるか {
            部品 = 部品.frame(false);
        }
        if let Some(案内) = &self.案内文指定 {
            部品 = 部品.hint_text(案内.clone());
        }
        部品
    }

    /// 部品を描画し、値が確定したら応答を発行する。`欄` は一行か複数行かと、egui の部品への指定を持つ。
    /// 部品の描き手が当たっていれば、egui の枠の代わりに描き手の図形を欄の矩形へ描き、
    /// 描き手が答えた内余白を欄の余白に当てる（`部品の置き方::calcテキスト入力の内余白`）。
    pub(super) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
        欄: 欄の組み方,
    ) -> egui::Response
    where
        M: Clone,
    {
        let 場所 = 取った場所::取る(ui);
        let 置き方 = 場所.置き方(部品の種類::入力欄);
        let 内余白 = 欄.calc内余白(置き方, ui);
        let 任せるか = 置き方.任せるか();
        let 見た目 = ui.visuals().clone();
        let 焦点 = self.現れたときに焦点を持つか.then(|| {
            現れたときの焦点::from描画前の欄(ui, self.確定時識別子.as_deref())
        });
        let 反応 = self.部品を置く(ui, 発行した応答, 焦点, |値| {
            let 部品 = self.共通の指定を適用する(
                欄.toテキスト入力の部品(値),
                任せるか,
                内余白,
                &見た目,
            );
            match 焦点 {
                Some(焦点) => 焦点.部品へ識別子を指定する(部品),
                None => 部品,
            }
        });
        if 反応.gained_focus()
            && let Some(応答) = &self.焦点が入ったら応答
        {
            発行した応答.push(応答.clone());
        }
        if let Some(名前) = self.読み上げの名前() {
            名前.反応へ付ける(&反応, egui::WidgetType::TextEdit);
        }
        場所.反応から入れる(
            部品の種類::入力欄,
            &反応,
            false,
            指定された面::スタイルから作る(&self.装飾値, ui.visuals()),
        );
        反応
    }

    /// egui の部品を置き、値が確定したら応答を発行する。発行の様式（毎キー・確定時のみ）はここで分ける。
    /// `部品を作る` は、編集中の文字列から、幅と余白と案内文まで指定した egui の部品を作る。
    /// `焦点` がある欄は、部品を置く前に、現れていれば焦点を求め、編集中の文字列の全部を選ぶ。
    fn 部品を置く(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
        焦点: Option<現れたときの焦点>,
        部品を作る: impl for<'a> Fn(&'a mut String) -> egui::TextEdit<'a>,
    ) -> egui::Response
    where
        M: Clone,
    {
        let Some(識別子) = &self.確定時識別子 else {
            let mut 値 = self.値.clone();
            if let Some(焦点) = 焦点 {
                焦点.現れていれば焦点を求める(ui, &値);
            }
            let 反応 = 文字入力の枠線を固定に合わせて描く(ui, |ui| {
                選ばれた項目と範囲選択の色::一時記憶から読む(ui)
                    .範囲選択の地を差し替えて描く(ui, 部品を作る(&mut 値))
            });
            文字を打つ部品の集まり::知らせる(ui.ctx(), &反応);
            if 反応.changed() {
                発行した応答.push((self.新しい値から応答を作る)(値));
            }
            return 反応;
        };
        let 置き場 = 下書きの置き場::新規(ui, 識別子);
        let 取り出した = 置き場.取り出す(ui, &self.値);
        if let Some(焦点) = 焦点 {
            焦点.現れていれば焦点を求める(ui, &取り出した.本文);
        }
        let mut 下書き = 取り出した.本文;
        let 反応 = 文字入力の枠線を固定に合わせて描く(ui, |ui| {
            選ばれた項目と範囲選択の色::一時記憶から読む(ui)
                .範囲選択の地を差し替えて描く(ui, 部品を作る(&mut 下書き))
        });
        文字を打つ部品の集まり::知らせる(ui.ctx(), &反応);
        let 外れた = 反応.lost_focus() || (取り出した.フォーカスを持っていた && !反応.has_focus());
        if !外れた {
            if let Some(装飾) = self.打ちかけの装飾
                && 下書き != self.値
            {
                装飾.部品の周りに枠線を描く(ui.painter(), 反応.rect, ui.visuals());
            }
            置き場.編集中なら保存する(ui, 下書き, self.値.clone(), 反応.has_focus());
            return 反応;
        }
        置き場.捨てる(ui);
        let 取り消した = ui.input(|入力| 入力.key_down(egui::Key::Escape));
        if 取り消した || 下書き == self.値 {
            if let Some(応答) = &self.取り消したら応答 {
                発行した応答.push(応答.clone());
            }
            return 反応;
        }
        発行した応答.push((self.新しい値から応答を作る)(下書き));
        反応
    }
}

impl<M: 'static> テキスト入力の共通<M> {
    pub(super) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> テキスト入力の共通<N> {
        let 元の変更 = self.新しい値から応答を作る;
        let 取り消したら応答 = self.取り消したら応答.map(&*応答を変換する);
        let 焦点が入ったら応答 = self.焦点が入ったら応答.map(&*応答を変換する);
        テキスト入力の共通 {
            値: self.値,
            新しい値から応答を作る: Box::new(move |値| {
                応答を変換する(元の変更(値))
            }),
            幅: self.幅,
            案内文指定: self.案内文指定,
            確定時識別子: self.確定時識別子,
            装飾値: self.装飾値,
            読み上げの名前指定: self.読み上げの名前指定,
            現れたときに焦点を持つか: self.現れたときに焦点を持つか,
            取り消したら応答,
            焦点が入ったら応答,
            打ちかけの装飾: self.打ちかけの装飾,
        }
    }
}
