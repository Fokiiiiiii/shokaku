import copy
import hashlib
import json
import os
import time
from pathlib import Path
from urllib.parse import urlsplit


with Path(__file__).with_name("sdk_fixtures.json").open(encoding="utf-8") as fixture_file:
    _FIXTURES = json.load(fixture_file)


def _request_object(body_bytes):
    if not body_bytes:
        return {}
    try:
        value = json.loads(body_bytes)
    except (UnicodeDecodeError, json.JSONDecodeError, TypeError):
        return {}
    return value if isinstance(value, dict) else {}


def _authorization_head(authorization_header):
    if not isinstance(authorization_header, (str, bytes)):
        return {}
    try:
        value = json.loads(authorization_header)
    except (UnicodeDecodeError, json.JSONDecodeError, TypeError):
        return {}
    if not isinstance(value, dict):
        return {}
    head = value.get("Head")
    return head if isinstance(head, dict) else {}


def _digest_value(namespace, value, length):
    seed = f"{namespace}:{value}".encode("utf-8")
    return hashlib.sha256(seed).hexdigest()[:length]


def _identity(device_id):
    uid_number = int(_digest_value("uid", device_id, 16), 16) % 100_000_000_000
    uid = f"{uid_number:011d}"
    token = _digest_value("token", device_id, 40)
    return uid, token


def _fixture_response(path):
    return copy.deepcopy(_FIXTURES[path]["response"])


def respond(method, path, authorization_header, body_bytes):
    method = str(method).upper()
    path = urlsplit(str(path)).path
    if method == "GET" and path == "/":
        return 200, copy.deepcopy(_FIXTURES["/"]["response"])
    if method != "POST":
        return 200, {"Code": 200, "Data": {}, "Msg": "OK"}

    if path in ("/common/config", "/common/version", "/common/client-info", "/user/pgs-oauth-code"):
        return 200, _fixture_response(path)
    if path == "/common/client-log" or path in ("/user/set", "/user/link", "/yostar/send-code"):
        return 200, {"Code": 200, "Data": {}, "Msg": "OK"}
    if path in ("/user/quick-login", "/user/detail"):
        response = _fixture_response(path)
        head = _authorization_head(authorization_header)
        device_id = head.get("DeviceID")
        if not isinstance(device_id, str):
            device_id = ""
        generated_uid, generated_token = _identity(device_id)
        uid = head.get("UID")
        token = head.get("Token")
        user_info = response["Data"]["UserInfo"]
        user_info["ID"] = os.environ.get("SHOKAKU_SDK_UID") or (
            uid if isinstance(uid, str) and uid.isdigit() else generated_uid
        )
        user_info["Token"] = token if isinstance(token, str) and token else generated_token
        user_info["DeviceID"] = device_id
        response["Data"]["ServerNowAt"] = int(time.time())
        return 200, response
    if path == "/yostar/get-auth":
        response = _fixture_response(path)
        request_data = _request_object(body_bytes)
        account = request_data.get("Account")
        if not isinstance(account, str):
            account = ""
        response["Data"]["UID"] = account
        response["Data"]["Account"] = account
        response["Data"]["Token"] = _digest_value("account-token", account, 40)
        return 200, response
    return 200, {"Code": 200, "Data": {}, "Msg": "OK"}
