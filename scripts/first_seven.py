"""Original shortcut for the seven-turn journal."""
if __package__:
    from .fork_sample import build, create
else:
    from fork_sample import build, create

if __name__ == "__main__":
    create("first-seven")
