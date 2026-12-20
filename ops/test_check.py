import datetime
import unittest
from unittest.mock import patch
import check


class Checks(unittest.TestCase):
    @patch("check.fetch")
    def test_coverage(self, fetch):
        config = dict(port=1, title="calendar", required=["holidays.js"], next_year_from=10)
        home = 'calendar<script src="/open-calendar/holidays.js">'
        data = ''.join(f'"2027-01-{n:02}":' for n in range(1, 16)) + '"2027-11-23":'
        fetch.side_effect = [home, data, home, data, "calendar"]
        self.assertEqual(check.check(config, datetime.date(2027, 9, 30)), "1 assets")
        with self.assertRaisesRegex(ValueError, "2028"):
            check.check(config, datetime.date(2027, 10, 1))
        with self.assertRaisesRegex(ValueError, "missing"):
            check.check(config, datetime.date.today())

    @patch("check.fetch")
    def test_wrong_document(self, fetch):
        config = dict(port=1, title="home", catalog="A", docs_port=2)
        fetch.side_effect = ["home", '<title>A docs</title><a href="A-doc-12345678901234567890.html">', "<title>B docs</title></main>"]
        with self.assertRaisesRegex(ValueError, "document"):
            check.check(config, datetime.date.today(), True)

    @patch("check.time.sleep")
    @patch("check.check")
    def test_retry(self, probe, sleep):
        probe.side_effect = [OSError(), "ok", ValueError(), ValueError(), ValueError()]
        self.assertEqual(check.run({}), "ok")
        with self.assertRaises(ValueError):
            check.run({})
        self.assertEqual(probe.call_count, 5)


if __name__ == "__main__":
    unittest.main()
