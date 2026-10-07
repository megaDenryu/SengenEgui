//! 二次元の描画の欄が、置いた線と円を視点で写した欄の位置へ描き（線の太さと円の半径は視点の倍率で変えない）、
//! 破線を切れた線で描き、欄の矩形で切り抜くことを確かめる。
//! 視点は図の原点を欄の(100, 100)へ置き、図の長さ1を2論理画素で描く。

mod common;

use common::drawing_area_shapes::{描いた図形, 欄だけの木};
use sengen_egui::{図の円, 図の折れ線, 図の点, 画素, 線の描き方, 色};

fn 横の折れ線(長さ: f64, 描き方: 線の描き方) -> 図の折れ線 {
    図の折れ線::生成する(
        vec![図の点::生成する(0.0, 0.0), 図の点::生成する(長さ, 0.0)],
        描き方,
    )
}

#[test]
fn 折れ線を視点で写した位置へ欄の論理画素の太さで描き_欄の矩形で切り抜く() {
    let eguiの本体 = egui::Context::default();
    let 図形一覧 = 描いた図形(&eguiの本体, &|| {
        欄だけの木(|欄| {
            欄.図形を置く(横の折れ線(
                10.0,
                線の描き方::生成する(画素(3.0), 色::WHITE),
            ))
        })
    });
    let 線分 = 図形一覧.iter().find_map(|(切り抜き, 図形)| match 図形 {
        egui::Shape::LineSegment { points, stroke } => Some((*切り抜き, *points, stroke.width)),
        egui::Shape::Path(道) => 道
            .points
            .first()
            .zip(道.points.last())
            .map(|(始め, 終わり)| (*切り抜き, [*始め, *終わり], 道.stroke.width)),
        _ => None,
    });
    let Some((切り抜き, [始め, 終わり], 太さ)) = 線分 else {
        panic!("折れ線を描いていない: {図形一覧:?}");
    };
    assert_eq!(終わり - 始め, egui::vec2(20.0, 0.0));
    assert!(切り抜き.min.y >= 50.0);
    assert_eq!(始め - 切り抜き.min, egui::vec2(100.0, 100.0));
    assert_eq!(太さ, 3.0);
}

#[test]
fn 破線の描き方は線を切れた線分で描く() {
    let eguiの本体 = egui::Context::default();
    let 図形一覧 = 描いた図形(&eguiの本体, &|| {
        欄だけの木(|欄| {
            欄.図形を置く(横の折れ線(
                30.0,
                線の描き方::生成する(画素(1.0), 色::WHITE).破線にする(画素(6.0), 画素(6.0)),
            ))
        })
    });
    let 線分の数 = 図形一覧
        .iter()
        .filter(|(_, 図形)| matches!(図形, egui::Shape::LineSegment { .. }))
        .count();
    assert_eq!(線分の数, 5);
}

#[test]
fn 円の半径は視点の倍率で変えない() {
    let eguiの本体 = egui::Context::default();
    let 図形一覧 = 描いた図形(&eguiの本体, &|| {
        欄だけの木(|欄| {
            欄.図形を置く(図の円::生成する(
                図の点::生成する(5.0, 5.0),
                画素(4.0),
                色::RED,
            ))
        })
    });
    let 円 = 図形一覧.iter().find_map(|(切り抜き, 図形)| match 図形 {
        egui::Shape::Circle(円) => Some((円.center - 切り抜き.min, 円.radius)),
        _ => None,
    });
    assert_eq!(円, Some((egui::vec2(110.0, 110.0), 4.0)));
}
