pub struct SlidingWindow {
    pub size: usize,
    pub slide: usize,
}

impl SlidingWindow {
    pub fn new(size: usize, slide: usize) -> Self { Self { size, slide } }
    
    pub fn windows_parallel(&self, text: &str) -> Vec<(usize, usize)> {
        use rayon::prelude::*;
        let n = text.len();
        let starts: Vec<usize> = (0..n).step_by(self.slide).collect();
        starts.into_par_iter().map(|start| {
            let end = (start + self.size).min(n);
            (start, end)
        }).collect()
    }
    
    pub fn windows(&self, text: &str) -> Vec<(usize, usize)> {
        let n = text.len();
        let mut start = 0;
        let mut out = Vec::new();
        while start < n {
            let end = (start + self.size).min(n);
            out.push((start, end));
            start += self.slide;
        }
        out
    }
    
    pub fn incremental_range(&self, text: &str, dirty_start: usize, dirty_len: usize) -> Vec<(usize, usize)> {
        let dirty_end = dirty_start + dirty_len;
        let mut out = Vec::new();
        for (s,e) in self.windows(text) {
            if !(e <= dirty_start || s >= dirty_end) {
                out.push((s,e));
            }
        }
        out
    }
}
