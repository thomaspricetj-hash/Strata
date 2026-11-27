"""
Sliding window simulation.
"""

class SlidingWindow:
    def __init__(self, size=4096, slide=1024):
        self.size = size
        self.slide = slide

    def windows(self, text: str):
        start = 0
        n = len(text)
        while start < n:
            end = min(start + self.size, n)
            yield start, end, text[start:end]
            start += self.slide

    def parse_incremental(self, text: str, dirty_range=None):
        # Simple simulation: parse only windows overlapping dirty range
        if dirty_range is None:
            dirty_range = (0, len(text))
        for start, end, chunk in self.windows(text):
            if end < dirty_range[0] or start > dirty_range[1]:
                continue
            yield start, chunk
