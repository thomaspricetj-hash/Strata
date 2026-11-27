"""
Multilayered Roundabout for Slid.
A circular buffer that decouples producer/consumer layers.
"""

from collections import deque
from threading import Lock

class Roundabout:
    def __init__(self, size=16, name="roundabout"):
        self.size = size
        self.name = name
        self.buffer = deque()
        self.lock = Lock()
        self.dropped = 0

    def put(self, item):
        with self.lock:
            if len(self.buffer) >= self.size:
                # drop oldest to make room - backpressure policy
                self.buffer.popleft()
                self.dropped += 1
            self.buffer.append(item)

    def get(self):
        with self.lock:
            if self.buffer:
                return self.buffer.popleft()
        return None

    def drain(self):
        with self.lock:
            items = list(self.buffer)
            self.buffer.clear()
            return items

    def stats(self):
        with self.lock:
            return {"size": len(self.buffer), "capacity": self.size, "dropped": self.dropped}
