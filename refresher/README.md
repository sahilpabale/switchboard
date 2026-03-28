# refresher

### this cargo project is for refreshing my knowlegde about all the concepts needed to build switchboard

### `spawn_thread_and_sleep.rs`
- learned how to spawn threads and understood how they function (all starts at the same time on different cores)
- used the `join` function to block the main thread to get the response from spawned threads
- used the clock's `time` to wait for X seconds to test the execution of main thread and the spawn threads
- a `spawned thread` can outlive the caller (unless the caller thread is the `main` thread)
- entire process is terminated when the `main` dies
- the `join` handle can be used to block on the `termination` of the `spawned thread`, including `recovering its panics`
