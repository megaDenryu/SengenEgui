//! 二次元の描画の欄の見本。見下ろし図のように、1辺256の正方形の図に左クリックで頂点を足して折れ線を描き、
//! 中ボタンのドラッグで図を平行移動し、ホイールでカーソルの下を中心に拡大縮小する。右クリックで線を消す。
//! 素の egui を使うのは、この起動の部分（ウインドウの作成・フォントの設定）だけである。
//! 起動: リポジトリルートで `cargo run --example drawing_area`

#![forbid(unsafe_code)]

mod screen;
mod state;

use eframe::egui;
use sengen_egui::日本語フォントの候補;

struct 二次元の描画の欄の見本 {
    状態: state::状態,
}

impl eframe::App for 二次元の描画の欄の見本 {
    fn update(&mut self, eguiの本体: &egui::Context, _枠: &mut eframe::Frame) {
        let 応答一覧 = screen::画面(&self.状態)
            .画面の全体へ地を塗らずに描画して集める(eguiの本体);
        for 応答 in 応答一覧 {
            self.状態.適用する(応答);
        }
    }
}

fn main() -> std::process::ExitCode {
    let 選択肢 = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(egui::vec2(960.0, 640.0)),
        ..Default::default()
    };
    let 結果 = eframe::run_native(
        "SengenEgui 二次元の描画の欄の見本",
        選択肢,
        Box::new(|ウィンドウを作るときの情報| {
            let 候補 = 日本語フォントの候補::標準で入っている候補();
            if let Err(失敗) =
                候補.最初に読めたものを設定する(&ウィンドウを作るときの情報.egui_ctx)
            {
                eprintln!("{失敗}。表示が崩れる場合は OS へ日本語フォントを導入する");
            }
            Ok(Box::new(二次元の描画の欄の見本 {
                状態: state::状態::default(),
            }))
        }),
    );
    match 結果 {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(原因) => {
            eprintln!("二次元の描画の欄の見本の起動に失敗した: {原因}");
            std::process::ExitCode::FAILURE
        }
    }
}
