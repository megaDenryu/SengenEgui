//! 足場テスト。選択欄と検索つき選択欄の「開いたら発する」が、開いたときに1回だけ発し、
//! 応答を受けて選択肢を増やすと、開いたままの一覧に増えた項目まで見えることを確かめる。

mod common;

use std::cell::Cell;

use common::output::{入力を指定して描画する, 見えている文字の数};
use common::ボタンの出来事;
use sengen_egui::{ノード, 検索つき選択欄, 選択欄, 選択肢};

#[derive(Clone, PartialEq, Debug)]
enum 応答 {
    開いた,
    選んだ(u32),
}

fn 木を組む(検索つき: bool, 個数: u32) -> ノード<応答> {
    let 一覧 = (0..個数)
        .map(|番号| 選択肢(format!("項目{番号}"), 応答::選んだ(番号)))
        .collect();
    if 検索つき {
        検索つき選択欄("欄", "現在", 一覧)
            .開いたら発する(応答::開いた)
            .into()
    } else {
        選択欄("欄", "現在", 一覧).開いたら発する(応答::開いた).into()
    }
}

struct 画面 {
    本体: egui::Context,
    検索つき: bool,
    個数: Cell<u32>,
    読み直した後の個数: u32,
    開いた回数: Cell<u32>,
}

impl 画面 {
    fn 描く(&self, 出来事一覧: Vec<egui::Event>) -> egui::FullOutput {
        let (応答一覧, 出力) = 入力を指定して描画する(
            &self.本体,
            egui::RawInput {
                events: 出来事一覧,
                ..Default::default()
            },
            &|| 木を組む(self.検索つき, self.個数.get()),
        );
        for 応答 in 応答一覧 {
            if 応答 == 応答::開いた {
                self.開いた回数.set(self.開いた回数.get() + 1);
                self.個数.set(self.読み直した後の個数);
            }
        }
        出力
    }

    fn 欄を押して落ち着くまで描く(&self) -> egui::FullOutput {
        let 位置 = egui::pos2(30.0, 20.0);
        let _ = self.描く(vec![egui::Event::PointerMoved(位置)]);
        for 押す in [true, false] {
            let _ = self.描く(vec![ボタンの出来事(
                位置,
                egui::PointerButton::Primary,
                押す,
            )]);
        }
        let mut 出力 = self.描く(vec![]);
        for _ in 0..5 {
            出力 = self.描く(vec![]);
        }
        出力
    }
}

#[test]
fn 開くと1回だけ発して増えた項目まで見える() {
    for (検索つき, 前の個数, 後の個数) in
        [(false, 3, 5), (false, 0, 2), (true, 3, 5), (true, 0, 2)]
    {
        let 画面 = 画面 {
            本体: egui::Context::default(),
            検索つき,
            個数: Cell::new(前の個数),
            読み直した後の個数: 後の個数,
            開いた回数: Cell::new(0),
        };
        let _ = 画面.描く(vec![]);
        let 開いた = 画面.欄を押して落ち着くまで描く();
        assert_eq!(画面.開いた回数.get(), 1, "検索つき={検索つき} 前={前の個数}");
        assert_eq!(
            見えている文字の数(&開いた, "項目"),
            usize::try_from(後の個数).unwrap(),
            "検索つき={検索つき} 前={前の個数}"
        );
        let 閉じた = 画面.欄を押して落ち着くまで描く();
        assert_eq!(見えている文字の数(&閉じた, "項目"), 0, "検索つき={検索つき}");
        assert_eq!(画面.開いた回数.get(), 1, "検索つき={検索つき}");
        let _ = 画面.欄を押して落ち着くまで描く();
        assert_eq!(画面.開いた回数.get(), 2, "検索つき={検索つき}");
    }
}
