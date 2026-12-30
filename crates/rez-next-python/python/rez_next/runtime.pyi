from collections.abc import Mapping, Sequence
from os import PathLike
from typing import TypedDict

class PackageCompletion(TypedDict):
    name: str
    versions: list[str]
    description: str | None

class ResolvedPackage(TypedDict):
    name: str
    version: str | None
    root: str | None
    tools: list[str]
    metadata: dict[str, object]

class Resolution(TypedDict):
    packages: list[ResolvedPackage]
    environment: dict[str, str]

class EnvironmentPlan(TypedDict):
    schema_version: int
    packages: list[ResolvedPackage]
    environment_keys: list[str]

class Session:
    def __init__(
        self,
        repositories: Sequence[PathLike[str] | str],
        *,
        parent: Mapping[str, str] | None = ...,
        platform: str | None = ...,
        arch: str | None = ...,
        follow_links: bool = ...,
    ) -> None: ...
    def refresh(self) -> None: ...
    def skipped_families(self) -> list[str]: ...
    def packages(self, prefix: str = ..., limit: int = ...) -> list[PackageCompletion]: ...
    def versions(self, name: str, prefix: str = ..., limit: int = ...) -> list[str]: ...
    def complete(self, prefix: str, limit: int = ...) -> list[str]: ...
    def resolve(self, requests: Sequence[str]) -> Resolution: ...
    def resolve_plan(self, requests: Sequence[str]) -> EnvironmentPlan: ...
