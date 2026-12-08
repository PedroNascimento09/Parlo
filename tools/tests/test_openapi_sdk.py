# SPDX-License-Identifier: AGPL-3.0-only
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import openapi_sdk


class GeneratedClientTests(unittest.TestCase):
    def spec(self):
        return json.loads(openapi_sdk.SPEC.read_text(encoding="utf-8"))

    def test_the_committed_client_is_what_the_spec_renders(self):
        self.assertEqual(
            openapi_sdk.OUTPUT.read_text(encoding="utf-8"),
            openapi_sdk.render(self.spec()),
        )

    def test_every_operation_becomes_a_method(self):
        rendered = openapi_sdk.render(self.spec())
        for operations in self.spec()["paths"].values():
            for operation in operations.values():
                self.assertIn(f"async {operation['operationId']}(", rendered)

    def test_a_new_operation_changes_the_output(self):
        changed = self.spec()
        changed["paths"]["/v1/extra"] = {
            "get": {
                "operationId": "listExtra",
                "summary": "Extra",
                "responses": {"200": {"description": "Extra"}},
            }
        }
        self.assertNotEqual(openapi_sdk.render(changed), openapi_sdk.render(self.spec()))


if __name__ == "__main__":
    unittest.main()
