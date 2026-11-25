import json
import unittest

from sdk_logic import respond


def authorization(device_id="device-12345678", uid="", token=""):
    return json.dumps(
        {
            "Head": {"DeviceID": device_id, "UID": uid, "Token": token},
            "Sign": "0" * 32,
        }
    )


class SdkLogicTests(unittest.TestCase):
    def test_all_fixture_endpoints_return_expected_envelopes(self):
        cases = [
            ("GET", "/", None, b""),
            ("POST", "/common/config", authorization(), b"{}"),
            ("POST", "/common/version", authorization(), b"{}"),
            ("POST", "/common/client-info", authorization(), b"{}"),
            ("POST", "/common/client-log", authorization(), b"{}"),
            ("POST", "/user/pgs-oauth-code", authorization(), b"{}"),
            ("POST", "/user/quick-login", authorization(), b"{}"),
            ("POST", "/user/detail", authorization(), b"{}"),
            ("POST", "/user/set", authorization(), b"{}"),
            ("POST", "/user/link", authorization(), b"{}"),
            ("POST", "/yostar/send-code", authorization(), b"{}"),
            ("POST", "/yostar/get-auth", authorization(), b'{"Account":"captain"}'),
        ]
        for method, path, auth_header, body in cases:
            with self.subTest(path=path):
                status, response = respond(method, path, auth_header, body)
                self.assertEqual(status, 200)
                self.assertEqual(response["Code"], 200 if path != "/user/pgs-oauth-code" else 100811)
                self.assertIn("Data", response)

    def test_device_identity_is_deterministic_and_has_expected_formats(self):
        auth_header = authorization("same-device")
        first = respond("POST", "/user/quick-login", auth_header, b"{}")[1]["Data"]["UserInfo"]
        second = respond("POST", "/user/detail", auth_header, b"{}")[1]["Data"]["UserInfo"]
        self.assertEqual(first["ID"], second["ID"])
        self.assertEqual(first["Token"], second["Token"])
        self.assertRegex(first["ID"], r"^\d{11}$")
        self.assertRegex(first["Token"], r"^[0-9a-f]{40}$")
        self.assertEqual(first["DeviceID"], "same-device")

    def test_numeric_head_uid_and_existing_token_are_returned(self):
        info = respond("POST", "/user/quick-login", authorization("device", "12345678901", "a" * 40), b"{}")[1]["Data"]["UserInfo"]
        self.assertEqual(info["ID"], "12345678901")
        self.assertEqual(info["Token"], "a" * 40)

    def test_invalid_authorization_is_tolerated(self):
        for auth_header in (None, "", "not json", "[]"):
            with self.subTest(auth_header=auth_header):
                status, response = respond("POST", "/user/quick-login", auth_header, b"{}")
                self.assertEqual(status, 200)
                self.assertEqual(response["Code"], 200)
                self.assertRegex(response["Data"]["UserInfo"]["ID"], r"^\d{11}$")
                self.assertRegex(response["Data"]["UserInfo"]["Token"], r"^[0-9a-f]{40}$")

    def test_yostar_auth_uses_account_and_deterministic_token(self):
        payload = b'{"Account":"captain"}'
        first = respond("POST", "/yostar/get-auth", None, payload)[1]["Data"]
        second = respond("POST", "/yostar/get-auth", None, payload)[1]["Data"]
        self.assertEqual(first["UID"], "captain")
        self.assertEqual(first["Account"], "captain")
        self.assertRegex(first["Token"], r"^[0-9a-f]{40}$")
        self.assertEqual(first["Token"], second["Token"])

    def test_unknown_post_returns_empty_success(self):
        status, response = respond("POST", "/unknown", "invalid", b"{}")
        self.assertEqual(status, 200)
        self.assertEqual(response, {"Code": 200, "Data": {}, "Msg": "OK"})


if __name__ == "__main__":
    unittest.main()
