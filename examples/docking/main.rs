//! パネルを置き直せるエディターの画面の見本。シーンビュー・見下ろし図・インスペクター・棚の4つのパネルを並べ、
//! タブのドラッグで別の枠へ移し、枠の縁へ落として枠を分け、ウインドウの外へ落として別の OS のウインドウへ出せる。
//! 素の egui と eframe を使うのは、この起動の部分（ウインドウの作成・テーマとフォントの設定・ウインドウを消す色）だけである。
//! eframe はビューポートを埋め込まない設定と即時のビューポートを描く役を自分で整えるため、別のウインドウを開ける。
//! eframe は持ち主のウインドウを作らないため、メインでないウインドウはいつも前に出す設定にする（screen.rs）。
//! 起動: リポジトリルートで `cargo run --example docking`

#![forbid(unsafe_code)]

mod contents;
mod frame_painter;
mod panels;
mod screen;

use eframe::egui;
use sengen_egui::{テーマ, 日本語フォントの候補, 明暗};

struct 並べ方の見本 {
    状態: screen::状態,
}

impl eframe::App for 並べ方の見本 {
    fn update(&mut self, eguiの本体: &egui::Context, _枠: &mut eframe::Frame) {
        let 応答一覧 = screen::画面(&self.状態)
            .画面の全体へ地を塗らずに描画して集める(eguiの本体);
        for 応答 in 応答一覧 {
            self.状態.適用する(応答);
        }
    }

    fn clear_color(&self, _見た目: &egui::Visuals) -> [f32; 4] {
        sengen_egui::色::from_rgb(40, 70, 110).to_normalized_gamma_f32()
    }
}

fn main() -> std::process::ExitCode {
    let 初めの状態 = match screen::状態::new() {
        Ok(状態) => 状態,
        Err(原因) => {
            eprintln!("初めの並べ方を作れなかった: {原因}");
            return std::process::ExitCode::FAILURE;
        }
    };
    let 選択肢 = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(egui::vec2(1100.0, 700.0)),
        ..Default::default()
    };
    let 結果 = eframe::run_native(
        "SengenEgui パネルを並べる見本",
        選択肢,
        Box::new(|ウィンドウを作るときの情報| {
            テーマ::基調から作る(明暗::濃色).適用する(&ウィンドウを作るときの情報.egui_ctx);
            let 候補 = 日本語フォントの候補::標準で入っている候補();
            if let Err(失敗) =
                候補.最初に読めたものを設定する(&ウィンドウを作るときの情報.egui_ctx)
            {
                eprintln!("{失敗}。表示が崩れる場合は OS へ日本語フォントを導入する");
            }
            Ok(Box::new(並べ方の見本 {
                状態: 初めの状態
            }))
        }),
    );
    match 結果 {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(原因) => {
            eprintln!("パネルを並べる見本の起動に失敗した: {原因}");
            std::process::ExitCode::FAILURE
        }
    }
}
