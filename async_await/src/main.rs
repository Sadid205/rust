// async fn great() -> String {
//     String::from("Hello")
// }

// async fn run() {
//     let msg = great().await;
//     println!("{msg}");
// }

// fn main () {
//     trpl::block_on(async {
//         run().await;
//     });
// }

// use std::time::Duration;
// use trpl;
// fn main() {
//     trpl::block_on(async {
//         println!("Hello from async Rust");
//         trpl::sleep(Duration::from_millis(2000)).await;
//         println!("Goodbye from async Rust");
//     });
// }

use std::time::Duration;
use trpl;

fn main() {
    trpl::block_on(async {
        let (tx, mut rx) = trpl::channel();

        // tx-এর কপি — দ্বিতীয় পাঠকের জন্য
        let tx1 = tx.clone();

        // প্রথম পাঠক — ৫০০ms পর পর (দ্রুত)
        let sender1 = async move {
            for v in ["hi", "from"] {
                tx1.send(v).unwrap();
                trpl::sleep(Duration::from_millis(500)).await;
            }
        };

        // দ্বিতীয় পাঠক — ১৫০০ms পর পর (ধীর)
        let sender2 = async move {
            for v in ["more", "messages"] {
                tx.send(v).unwrap();
                trpl::sleep(Duration::from_millis(1500)).await;
            }
        };

        // গ্রহণকারী
        let receiver = async {
            while let Some(v) = rx.recv().await {
                println!("পেলাম: {v}");
            }
        };

        // তিনটাই একসাথে
        trpl::join!(sender1, sender2, receiver);
    });
}
