from pathlib import Path

import dagger
from dagger import function, object_type


def _repo_root_from_module() -> Path:
    # dagger/ -> greenfield-webapp-url-shortener/ -> scenarios/ -> repo root
    return Path(__file__).resolve().parents[4]


def _read(path_from_repo_root: str) -> str:
    return (_repo_root_from_module() / path_from_repo_root).read_text(encoding="utf-8")


@object_type
class GreenfieldUrlShortenerDemo:
    @function
    async def overview(self) -> str:
        return (
            "Greenfield URL shortener demo: "
            "requirements -> spec -> AC -> plan -> run -> evidence -> review -> codeintel"
        )

    @function
    async def requirements(self) -> str:
        return _read("scenarios/greenfield-webapp-url-shortener/requirements.md")

    @function
    async def workflow(self) -> str:
        return _read("scenarios/greenfield-webapp-url-shortener/workflow.md")

    @function
    async def notebook_path(self) -> str:
        return "scenarios/greenfield-webapp-url-shortener/notebooks/01-greenfield-webapp-url-shortener.ipynb"

    @function
    async def quickstart(self) -> str:
        return (
            "1. Open the notebook at "
            "scenarios/greenfield-webapp-url-shortener/notebooks/01-greenfield-webapp-url-shortener.ipynb\n"
            "2. Keep DRY_RUN=True to walk through the commands without requiring finished CLIs\n"
            "3. Switch DRY_RUN=False once spec/stc/runtime/review/codeintel commands exist"
        )
