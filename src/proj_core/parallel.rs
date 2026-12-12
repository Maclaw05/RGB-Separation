use std::num::NonZeroUsize;
use std::thread;

const MIN_CHUNK: usize = 16 * 1024;

pub fn map<S: Sync, T: Send>(input: &[S], f: impl Fn(&S) -> T + Sync) -> Vec<T> {
    let threads = thread::available_parallelism().map_or(1, NonZeroUsize::get);
    let chunk = input.len().div_ceil(threads).max(MIN_CHUNK);
    if input.len() <= chunk {
        return input.iter().map(f).collect();
    }

    let f = &f;
    thread::scope(|scope| {
        let workers: Vec<_> = input
            .chunks(chunk)
            .map(|part| scope.spawn(move || part.iter().map(f).collect::<Vec<T>>()))
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| {
                worker
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    })
}
