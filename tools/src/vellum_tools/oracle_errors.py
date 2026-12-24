"""What the oracle exporters raise."""


class Unsupported(Exception):
    """A scenario, or a part of one, outside what the exporter can say in XMage's terms."""
