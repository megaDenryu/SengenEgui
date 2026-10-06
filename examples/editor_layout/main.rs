//! エディターの最初の画面の見本。ウインドウ1つに、幅を変えられる左のパネルと、エンジンが絵を描くシーンビューの欄を並べる。
//! エンジンの代わりに、eframe がウインドウを消す色（`clear_color`）で欄の下の絵を表す。欄と中央の区画が塗らないため、その色が欄に見える。
//! 素の egui を使うのは、この起動の部分（ウインドウの作成・テーマとフォントの設定・ウインドウを消す色）だけである。
//! 起動: リポジトリルートで `cargo run --example editor_layout`

#![forbid(unsafe_code)]

mod screen;
mod styles;

use eframe::egui;
use sengen_egui::日本語フォントの候補;

struct エディターの見本 {
    状態: screen::状態,
}

impl eframe::App for エディターの見本 {
    fn update(&mut self, eguiの本体: &egui::Context, _枠: &mut eframe::Frame) {
        let 応答一覧 = screen::画面(&self.状態)
            .画面の全体へ地を塗らずに描画して集める(eguiの本体);
        for 応答 in 応答一覧 {
            self.状態.適用する(応答);
        }
    }

    fn clear_color(&self, _見た目: &egui::Visuals) -> [f32; 4] {
        styles::エンジンの絵の代わりの色.to_normalized_gamma_f32()
    }
}

fn main() -> std::process::ExitCode {
    let 選択肢 = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(egui::vec2(960.0, 640.0)),
        ..Default::default()
    };
    let 結果 = eframe::run_native(
        "SengenEgui エディターの見本",
        選択肢,
        Box::new(|ウィンドウを作るときの情報| {
            styles::画面のテーマ.適用する(&ウィンドウを作るときの情報.egui_ctx);
            let 候補 = 日本語フォントの候補::標準で入っている候補();
            if let Err(失敗) =
                候補.最初に読めたものを設定する(&ウィンドウを作るときの情報.egui_ctx)
            {
                eprintln!("{失敗}。表示が崩れる場合は OS へ日本語フォントを導入する");
            }
            Ok(Box::new(エディターの見本 {
                状態: screen::状態::default(),
            }))
        }),
    );
    match 結果 {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(原因) => {
            eprintln!("エディターの見本の起動に失敗した: {原因}");
            std::process::ExitCode::FAILURE
        }
    }
}
