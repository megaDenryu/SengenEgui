//! 画面の上で何が何より手前に出るかを決める層である。egui の `Order` と `LayerId::new` を名指すのは、この層のファイルだけである。

#[path = "重なりの層def.rs"]
mod 重なりの層def;

pub use 重なりの層def::重なりの層;
