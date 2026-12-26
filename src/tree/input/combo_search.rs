//! 検索つき選択欄。選択欄と同じく押すと選択肢の一覧が開くが、一覧の先頭に絞り込みの文字を入れる欄を持ち、
//! 項目が数百あっても、入れた文字を含む項目だけへ絞って選べる。絞り込みの文字は一覧を開いている間だけ egui の一時記憶に置き、
//! 一覧を閉じると消す（利用する側の状態にも応答にも出ない）。選ばれている項目の見せ方は選択欄と同じである。

use std::rc::Rc;

use super::combo_full_height::全項目の高さの記憶;
use super::combo_size_key::開いた一覧の鍵;
use super::選択欄の閉じた欄の見積もり::閉じた欄の大きさを見積もる;
use super::選択肢の元def::選択肢の元;
use crate::measure::{大きさの見積もり, 置ける範囲, 論理画素};
use crate::style::スタイル;
use crate::theme::{押せる部品の上のカーソル, 選ばれた項目と範囲選択の色};
use crate::tree::container::浮かぶ物を置ける領域;
use crate::tree::input::combo::選択肢;
use crate::tree::大きさを見積もる材料;
use crate::tree::操作の途中を分ける鍵def::操作の途中を分ける鍵;
use crate::tree::読み上げの名前def::読み上げの名前;
use crate::部品の描き手の差し替え::{
    取った場所, 指定された面, 見た目を変えて描く, 部品の種類, 部品の面を消す,
};

const 既定の案内文: &str = "絞り込み";
/// 一覧の高さの既定。項目がこれを超えるとスクロールする。
const 既定の一覧の高さ: 論理画素 = 論理画素::生成する(300.0);

/// 検索つき選択欄型とは、絞り込みの文字を入れて選択肢の一覧を絞れる、1つ選ぶ部品の記述のことである。
/// 開いた一覧は、全項目が `一覧の高さ` に収まれば全項目が見える高さで、収まらなければ `一覧の高さ` で開き、絞り込んでも高さを変えない。
/// 開いている間に選択肢の数が変わっても、一覧は開いたままで高さを変えない。閉じてから次に開くと、そのときの数に合う高さで開く。
pub struct 検索つき選択欄型<M> {
    識別子: String,
    現在の表示文字列: String,
    選択肢の元: 選択肢の元<M>,
    幅指定: Option<論理画素>,
    案内文: String,
    一覧の高さ: 論理画素,
    読み上げの名前指定: Option<読み上げの名前>,
    開いたら知らせる応答: Option<M>,
}

impl<M> 検索つき選択欄型<M> {
    pub(crate) fn 新規(
        識別子: String,
        現在の表示文字列: String,
        選択肢一覧: Vec<選択肢<M>>,
    ) -> Self {
        Self {
            識別子,
            現在の表示文字列,
            選択肢の元: 選択肢の元::全部(選択肢一覧),
            幅指定: None,
            案内文: 既定の案内文.to_owned(),
            一覧の高さ: 既定の一覧の高さ,
            読み上げの名前指定: None,
            開いたら知らせる応答: None,
        }
    }

    pub(crate) fn 開いたときに組む(
        識別子: String,
        現在の表示文字列: String,
        数: usize,
        組む: impl Fn() -> Vec<選択肢<M>> + 'static,
    ) -> Self {
        Self {
            選択肢の元: 選択肢の元::開いたときに組む {
                数,
                組む: Rc::new(組む),
            },
            ..Self::新規(識別子, 現在の表示文字列, Vec::new())
        }
    }

    /// 画面の読み上げの道具が、この欄を呼ぶ名前を指定する。指定しなければ名前を出さない。
    pub fn 読み上げの名前(mut self, 名前: impl Into<String>) -> Self {
        self.読み上げの名前指定 = Some(読み上げの名前::新規(名前));
        self
    }

    /// 閉じているときの欄の幅を指定する。
    pub fn 幅(mut self, 幅: 論理画素) -> Self {
        self.幅指定 = Some(幅);
        self
    }

    /// 絞り込みの文字を入れる欄の、未入力のときの案内文を指定する。既定は「絞り込み」である。
    pub fn 案内文(mut self, 案内: impl Into<String>) -> Self {
        self.案内文 = 案内.into();
        self
    }

    /// 一覧のスクロールする領域の高さの上限を指定する。既定は300論理画素である。浮かぶ物を置ける領域の高さに収まらないときは、領域に収まる高さにする。
    /// egui が一覧を最初に測る大きさの上限（既定は縦400論理画素）より高くは開かない。
    pub fn 一覧の高さ(mut self, 高さ: 論理画素) -> Self {
        self.一覧の高さ = 高さ;
        self
    }

    /// 一覧が閉じた状態から開いた描画で、指定した応答を1回発行する。開いている間と閉じるときは発行しない。
    /// 利用する側は、この応答で選択肢の元を読み直せる。開いた次の描画で選択肢の数が変わっていれば、一覧を開いたまま、その数に合う高さへ測り直す。
    pub fn 開いたら発する(mut self, 応答: M) -> Self {
        self.開いたら知らせる応答 = Some(応答);
        self
    }

    /// 閉じた欄の枠を含めた大きさを、描く前に見積もる。開いた一覧は浮かぶ物なので、見積もりに入れない。
    pub(crate) fn 大きさを見積もる(
        &self,
        材料: &大きさを見積もる材料,
        _範囲: 置ける範囲,
    ) -> 大きさの見積もり {
        閉じた欄の大きさを見積もる(
            材料,
            &self.現在の表示文字列,
            &スタイル::無指定,
            self.幅指定,
        )
    }
}

impl<M: 'static> 検索つき選択欄型<M> {
    /// 応答型を別の型へ写す。ノードの `写す` から呼ばれる。
    pub(crate) fn 写す<N: 'static>(
        self,
        応答を変換する: Rc<dyn Fn(M) -> N>,
    ) -> 検索つき選択欄型<N> {
        let 変換する = &*応答を変換する;
        検索つき選択欄型 {
            識別子: self.識別子,
            現在の表示文字列: self.現在の表示文字列,
            選択肢の元: self.選択肢の元.写す(Rc::clone(&応答を変換する)),
            幅指定: self.幅指定,
            案内文: self.案内文,
            一覧の高さ: self.一覧の高さ,
            読み上げの名前指定: self.読み上げの名前指定,
            開いたら知らせる応答: self.開いたら知らせる応答.map(変換する),
        }
    }
}

/// 項目の表示文字列が、絞り込みの文字を含むか。大文字と小文字は区別しない。絞り込みの文字が空なら全項目が含む。
fn 絞り込みに合うか(表示文字列: &str, 絞り込み: &str) -> bool {
    表示文字列.to_lowercase().contains(&絞り込み.to_lowercase())
}

impl<M: Clone> 検索つき選択欄型<M> {
    /// 検索つき選択欄を描く。部品の描き手が当たっていれば、egui の閉じた欄の地と枠の代わりに、描き手の図形を閉じた欄の矩形へ描く。
    /// 開いた一覧は描き手を呼ばず、egui が描く。
    pub(crate) fn 描画する(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::Response {
        let 場所 = 取った場所::取る(ui);
        let 結果 = if 場所.任せるか() {
            let 置き方 = 場所.置き方(部品の種類::選択欄);
            見た目を変えて描く(ui, 部品の面を消す, |内側| {
                置き方.選択欄の文字と矢印の間隔を当てる(内側);
                self.欄を描く(内側, 発行した応答)
            })
        } else {
            self.欄を描く(ui, 発行した応答)
        };
        if let Some(名前) = &self.読み上げの名前指定 {
            名前.反応へ付ける(&結果.response, egui::WidgetType::ComboBox);
        }
        場所.反応から入れる(
            部品の種類::選択欄,
            &結果.response,
            結果.inner.is_some(),
            指定された面::無し,
        );
        結果.response
    }

    /// 閉じた欄と、開いたときの絞り込みつきの一覧を描く。
    /// 返す値の `inner` は、一覧が開いているときだけ Some になる。
    fn 欄を描く(
        &self,
        ui: &mut egui::Ui,
        発行した応答: &mut Vec<M>,
    ) -> egui::InnerResponse<Option<()>> {
        let 欄の識別子 = 操作の途中を分ける鍵::識別子へ混ぜる(
            ui.ctx(),
            egui::Id::new(&self.識別子),
        );
        let 絞り込みの記憶 = 欄の識別子.with("検索つき選択欄の絞り込み");
        let 焦点の記憶 = 欄の識別子.with("検索つき選択欄の焦点");
        let 鍵 = 開いた一覧の鍵::from欄の状態(ui, &self.識別子, self.選択肢の元.数());
        if 鍵.開き直したか() {
            // 開き直した一覧の絞り込みの欄は新しい部品なので、焦点を求め直す。
            ui.data_mut(|記憶域| 記憶域.remove::<bool>(焦点の記憶));
        }
        let 高さの記憶 = 全項目の高さの記憶::from開いた一覧の鍵(&鍵);
        // 一覧のスクロール領域が高さを決めるため、欄の側の高さの上限は設けない。
        let mut 欄 = egui::ComboBox::from_id_salt(鍵.eguiへ渡す値())
            .selected_text(self.現在の表示文字列.clone())
            .height(f32::INFINITY)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        if let Some(幅) = self.幅指定 {
            欄 = 欄.width(幅.eguiへ渡す値());
        }
        let 選択の色 = 選ばれた項目と範囲選択の色::一時記憶から読む(ui);
        let 結果 = 欄.show_ui(ui, |内側| {
            self.一覧を描く(
                内側,
                (絞り込みの記憶, 焦点の記憶),
                &高さの記憶,
                &選択の色,
                発行した応答,
            );
        });
        鍵.開いたら知らせる(
            ui,
            結果.inner.is_some(),
            self.開いたら知らせる応答.as_ref(),
            発行した応答,
        );
        if 結果.inner.is_none() {
            ui.data_mut(|記憶域| {
                記憶域.remove::<String>(絞り込みの記憶);
                記憶域.remove::<bool>(焦点の記憶);
            });
        }
        結果
    }

    fn 一覧を描く(
        &self,
        内側: &mut egui::Ui,
        (絞り込みの記憶, 焦点の記憶): (egui::Id, egui::Id),
        高さの記憶: &全項目の高さの記憶,
        選択の色: &選ばれた項目と範囲選択の色,
        発行した応答: &mut Vec<M>,
    ) {
        let mut 絞り込み = 内側
            .data(|記憶域| 記憶域.get_temp::<String>(絞り込みの記憶))
            .unwrap_or_default();
        let 入力欄 = 内側.add(
            egui::TextEdit::singleline(&mut 絞り込み)
                .hint_text(self.案内文.clone())
                .desired_width(f32::INFINITY),
        );
        if 内側
            .data(|記憶域| 記憶域.get_temp::<bool>(焦点の記憶))
            .is_none()
        {
            入力欄.request_focus();
            内側.data_mut(|記憶域| 記憶域.insert_temp(焦点の記憶, true));
        }
        let 組んだ選択肢 = self.選択肢の元.開いたときの選択肢();
        let 合う項目: Vec<&選択肢<M>> = 組んだ選択肢
            .一覧()
            .iter()
            .filter(|項目| 絞り込みに合うか(項目.表示文字列(), &絞り込み))
            .collect();
        let 確定の入力 =
            入力欄.lost_focus() && 内側.input(|入力| 入力.key_pressed(egui::Key::Enter));
        let mut 選んだ応答 = 確定の入力
            .then(|| 合う項目.first().map(|項目| 項目.応答().clone()))
            .flatten();
        let 上限 = self.calc領域に収まる一覧の高さ(内側, 入力欄.rect.height());
        高さの記憶.スクロール領域を描く(内側, 上限, !絞り込み.is_empty(), |一覧| {
            for 項目 in &合う項目 {
                let 選ばれている = 項目.表示文字列() == self.現在の表示文字列;
                let 文字 = 選択の色.選択できる項目の文字(項目.表示文字列(), 選ばれている);
                let 反応 = 一覧.selectable_label(選ばれている, 文字);
                押せる部品の上のカーソル::ポインタが乗っていればカーソルの形にする(一覧, &反応);
                if 反応.clicked() {
                    選んだ応答 = Some(項目.応答().clone());
                }
            }
        });
        if let Some(応答) = 選んだ応答 {
            発行した応答.push(応答);
            絞り込み.clear();
            内側.close();
        }
        内側.data_mut(|記憶域| 記憶域.insert_temp(絞り込みの記憶, 絞り込み));
    }

    /// 指定した一覧の高さの上限を、浮かぶ物を置ける領域の高さから、枠の余白と絞り込みの入力欄を引いた高さまでに収めた値を計算する。
    fn calc領域に収まる一覧の高さ(
        &self, 内側: &egui::Ui, 入力欄の高さ: f32
    ) -> f32 {
        let 枠の余白 = egui::Frame::popup(内側.style()).total_margin().sum().y;
        let 入力欄の分 = 入力欄の高さ + 内側.spacing().item_spacing.y;
        let 領域の高さ = 浮かぶ物を置ける領域::from残りの範囲(内側.ctx())
            .矩形()
            .height();
        let 領域に収まる高さ = 領域の高さ - 枠の余白 - 入力欄の分;
        self.一覧の高さ
            .eguiへ渡す値()
            .min(領域に収まる高さ)
            .max(0.0)
    }
}
