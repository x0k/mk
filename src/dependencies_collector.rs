pub struct DependenciesCollector<'a> {
    content: &'a str,
    word_begin: Option<usize>,
}

impl<'a> DependenciesCollector<'a> {
    pub fn new(content: &'a str) -> Self {
        Self {
            content,
            word_begin: None,
        }
    }

    fn start_if_not_started(&mut self, start: usize) {
        if self.word_begin.is_none() {
            self.word_begin = Some(start);
        }
    }

    fn collect_if_started(&mut self, end: usize, deps: &mut Vec<&'a str>) {
        if let Some(begin) = self.word_begin.take() {
            deps.push(&self.content[begin..end]);
        }
    }

    pub fn collect(&mut self) -> (usize, Vec<&'a str>) {
        let mut deps = Vec::new();
        for (i, c) in self.content.char_indices() {
            if c == '\n' {
                self.collect_if_started(i, &mut deps);
                return (i, deps);
            }
            if c.is_whitespace() {
                self.collect_if_started(i, &mut deps);
                continue;
            }
            self.start_if_not_started(i);
        }
        let l = self.content.len();
        self.collect_if_started(l, &mut deps);
        (l, deps)
    }
}
