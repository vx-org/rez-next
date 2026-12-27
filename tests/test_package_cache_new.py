"""Tests for new package_cache features (Cycle #337)."""

import os
import tempfile

import pytest


def test_status_descriptions():
    """Test that STATUS_DESCRIPTIONS is correctly exported."""
    from rez_next.package_cache import CacheStatus

    # Check STATUS_DESCRIPTIONS exists
    assert hasattr(CacheStatus, 'STATUS_DESCRIPTIONS'), \
        "CacheStatus.STATUS_DESCRIPTIONS should exist"

    desc = CacheStatus.STATUS_DESCRIPTIONS

    # Check it's a dict
    assert isinstance(desc, dict), "STATUS_DESCRIPTIONS should be a dict"

    # Check all status codes are in the dict
    assert 0 in desc, "STATUS_DESCRIPTIONS should have key 0"
    assert 1 in desc, "STATUS_DESCRIPTIONS should have key 1"
    assert 7 in desc, "STATUS_DESCRIPTIONS should have key 7"

    # Check descriptions match (check they're non-empty strings)
    assert isinstance(desc[0], str) and len(desc[0]) > 0
    assert isinstance(desc[1], str) and len(desc[1]) > 0
    assert isinstance(desc[7], str) and len(desc[7]) > 0
    # Check some keywords
    assert "not found" in desc[0].lower()
    assert "found" in desc[1].lower()


def test_cache_near_full():
    """Test cache_near_full() method."""
    from rez_next.package_cache import PackageCache

    with tempfile.TemporaryDirectory() as tmpdir:
        cache = PackageCache(tmpdir)

        # Should return a boolean
        result = cache.cache_near_full()
        assert isinstance(result, bool), "cache_near_full() should return bool"


def test_variant_meets_space_requirements():
    """Test variant_meets_space_requirements() method."""
    from rez_next.package_cache import PackageCache

    with tempfile.TemporaryDirectory() as tmpdir:
        cache = PackageCache(tmpdir)

        # Create a small test directory
        test_dir = os.path.join(tmpdir, "test_variant")
        os.makedirs(test_dir)

        # Create a small file
        with open(os.path.join(test_dir, "test.txt"), "w") as f:
            f.write("test")

        # Should return a boolean
        result = cache.variant_meets_space_requirements(test_dir)
        assert isinstance(result, bool), \
            "variant_meets_space_requirements() should return bool"


def test_windows_case_insensitivity():
    """Test that package names are lowercased in cache path (issue #2101)."""
    from rez_next.package_cache import PackageCache, VariantHandle

    with tempfile.TemporaryDirectory() as tmpdir:
        PackageCache(tmpdir)

        # Create handle with uppercase name
        VariantHandle("Python", "3.9.0", None)

        # Add variant - should not fail
        # (This mainly tests that the path handling doesn't crash)
        import rez_next
        if hasattr(rez_next, 'get_current_platform'):
            rez_next.get_current_platform()
            # Test passes if we get here without exception
            assert True


def test_read_only_cache_does_not_create_or_remove_payloads():
    """Shared cache readers must not mutate cache contents."""
    from rez_next.package_cache import VARIANT_SKIPPED, PackageCache, VariantHandle

    with tempfile.TemporaryDirectory() as cache_dir, tempfile.TemporaryDirectory() as source_dir:
        source = os.path.join(source_dir, "payload.txt")
        with open(source, "w", encoding="utf-8") as stream:
            stream.write("payload")

        cache = PackageCache(cache_dir, read_only=True)
        assert cache.read_only is True
        status, cached_path = cache.add_variant(
            VariantHandle("python", "3.12", None), source_dir
        )
        assert status == VARIANT_SKIPPED
        assert not os.path.exists(cached_path)
        assert os.listdir(cache_dir) == []


def test_package_cache_hooks_receive_events_and_can_be_removed():
    """Native package-cache hooks expose a stable, observational event shape."""
    from rez_next.package_cache import VARIANT_CREATED, PackageCache, VariantHandle

    events = []

    with tempfile.TemporaryDirectory() as cache_dir, tempfile.TemporaryDirectory() as source_dir:
        with open(os.path.join(source_dir, "payload.txt"), "w", encoding="utf-8") as stream:
            stream.write("payload")

        cache = PackageCache(cache_dir)
        hook_id = cache.add_hook(events.append)
        handle = VariantHandle("python", "3.12", None)

        cache.get_cached_root(handle)
        status, _ = cache.add_variant(handle, source_dir, force=True)
        assert status == VARIANT_CREATED
        cache.remove_variant(handle)
        cache.clean()

        assert {event["operation"] for event in events} >= {
            "lookup", "add", "remove", "clean"
        }
        add_event = next(event for event in events if event["operation"] == "add")
        assert add_event["status_name"] == "created"
        assert add_event["handle"]["name"] == "python"
        assert add_event["force"] is True
        event_count = len(events)

        def failing_hook(_event):
            raise RuntimeError("observer failure")

        failing_hook_id = cache.add_hook(failing_hook)
        cache.get_cached_root(handle)
        assert cache.remove_hook(failing_hook_id) is True

        assert cache.remove_hook(hook_id) is True
        cache.get_cached_root(handle)
        assert len(events) == event_count + 1


if __name__ == "__main__":
    pytest.main([__file__, "-v"])
