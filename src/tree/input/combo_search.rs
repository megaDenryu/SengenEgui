//! 検索つき選択欄。選択欄と同じく押すと選択肢の一覧が開くが、一覧の先頭に絞り込みの文字を入れる欄を持ち、
//! 項目が数百あっても、入れた文字を含む項目だけへ絞って選べる。絞り込みの文字は一覧を開いている間だけ egui の一時記憶に置き、
//! 一覧を閉じると消す（利用する側の状態にも応答にも出ない）。選ばれている項目の見せ方は選択欄と同じである。

use crate::measure::論理画素;
use crate::theme::{押せる部品の上のカーソル, 選ばれた項目と範囲選択の色};
use crate::tree::input::combo::選択肢;
use crate::部品の描き手の差し替え::{
    取った場所, 指定された面, 見た目を変えて描く, 部品の種類, 部品の面を消す,
};

const 既定の案内文: &str = "絞り込み";
/// 一覧の高さの既定。項目がこれを超えるとスクロールする。
const 既定の一覧の高さ: 論理画素 = 論理画素::生成する(300.0);

/// 検索つき選択欄型とは、絞り込みの文字を入れて選択肢の一覧を絞れる、1つ選ぶ部品の記述のことである。
pub struct 検索つき選択欄型<M> {
    識別子: String,
    現在の表示文字列: String,
    選択肢一覧: Vec<(String, M)>,
    幅指定: Option<論理画素>,
    案内文: String,
    一覧の高さ: 論理画素,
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
            選択肢一覧: 選択肢一覧
                .into_iter()
                .map(選択肢::into表示文字列と応答)
                .collect(),
            幅指定: None,
            案内文: 既定の案内文.to_owned(),
            一覧の高さ: 既定の一覧の高さ,
        }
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

    /// 一覧のスクロールする領域の高さの上限を指定する。既定は300論理画素である。
    pub fn 一覧の高さ(mut self, 高さ: 論理画素) -> Self {
        self.一覧の高さ = 高さ;
        self
    }

    /// 応答型を別の型へ写す。ノードの `写す` から呼ばれる。
    pub(crate) fn 写す<N>(
        self, 応答を変換する: &dyn Fn(M) -> N
    ) -> 検索つき選択欄型<N> {
        検索つき選択欄型 {
            識別子: self.識別子,
            現在の表示文字列: self.現在の表示文字列,
            選択肢一覧: self
                .選択肢一覧
                .into_iter()
                .map(|(文字列, 応答)| (文字列, 応答を変換する(応答)))
                .collect(),
            幅指定: self.幅指定,
            案内文: self.案内文,
            一覧の高さ: self.一覧の高さ,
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
            見た目を変えて描く(ui, 部品の面を消す, |内側| {
                self.欄を描く(内側, 発行した応答)
            })
        } else {
            self.欄を描く(ui, 発行した応答)
        };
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
        let 絞り込みの記憶 = egui::Id::new((&self.識別子, "検索つき選択欄の絞り込み"));
        let 焦点の記憶 = egui::Id::new((&self.識別子, "検索つき選択欄の焦点"));
        let mut 欄 = egui::ComboBox::from_id_salt(self.識別子.clone())
            .selected_text(self.現在の表示文字列.clone())
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        if let Some(幅) = self.幅指定 {
            欄 = 欄.width(幅.eguiへ渡す値());
        }
        let 選択の色 = 選ばれた項目と範囲選択の色::一時記憶から読む(ui);
        let 結果 = 欄.show_ui(ui, |内側| {
            self.一覧を描く(内側, 絞り込みの記憶, 焦点の記憶, &選択の色, 発行した応答);
        });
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
        絞り込みの記憶: egui::Id,
        焦点の記憶: egui::Id,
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
        let 合う項目: Vec<&(String, M)> = self
            .選択肢一覧
            .iter()
            .filter(|(文字列, _)| 絞り込みに合うか(文字列, &絞り込み))
            .collect();
        let 確定の入力 =
            入力欄.lost_focus() && 内側.input(|入力| 入力.key_pressed(egui::Key::Enter));
        let mut 選んだ応答 = 確定の入力
            .then(|| 合う項目.first().map(|項目| 項目.1.clone()))
            .flatten();
        egui::ScrollArea::vertical()
            .max_height(self.一覧の高さ.eguiへ渡す値())
            .show(内側, |一覧| {
                for (文字列, 応答) in &合う項目 {
                    let 選ばれている = *文字列 == self.現在の表示文字列;
                    let 文字 = 選択の色.選択できる項目の文字(文字列, 選ばれている);
                    let 反応 = 一覧.selectable_label(選ばれている, 文字);
                    押せる部品の上のカーソル::ポインタが乗っていればカーソルの形にする(一覧, &反応);
                    if 反応.clicked() {
                        選んだ応答 = Some(応答.clone());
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
}
