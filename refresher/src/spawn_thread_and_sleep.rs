use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn spawn_thread_and_sleep() {
    let _counter = Arc::new(Mutex::new(0));

    // let handle: thread::JoinHandle<&str> = thread::spawn(|| {
    //     println!("inside thread");
    //     "hey!"
    // });

    let sleep_2 = thread::spawn(|| wait_for(2));
    let sleep_3 = thread::spawn(|| wait_for(3));
    let sleep_2_ag = thread::spawn(|| wait_for(2));
    let sleep_5 = thread::spawn(|| wait_for(5));

    println!("1st");
    println!("2nd");

    sleep_2.join().unwrap();
    sleep_3.join().unwrap();
    sleep_2_ag.join().unwrap();
    sleep_5.join().unwrap();

    // main thread blocks here until the spawned thread finishes
    // let result = handle.join().unwrap();
}

fn wait_for(time: u64) {
    // snapshot taken of the current passed time
    let now = SystemTime::now();

    println!(
        "time -- {}",
        now.duration_since(UNIX_EPOCH).unwrap().as_millis()
    );
    thread::sleep(Duration::from_secs(time));

    let after = SystemTime::now();
    println!(
        "after {time} -- {}",
        after.duration_since(UNIX_EPOCH).unwrap().as_millis()
    );
    println!("waited for {} secs", time);
}

// OUTPUT
//
// time -- 1774671915018
// time -- 1774671915018
// time -- 1774671915018
// time -- 1774671915018
// 1st
// 2nd
// after 2 -- 1774671917021
// waited for 2 secs
// after 2 -- 1774671917021
// waited for 2 secs
// after 3 -- 1774671918019
// waited for 3 secs
// after 5 -- 1774671920019
// waited for 5 secs
