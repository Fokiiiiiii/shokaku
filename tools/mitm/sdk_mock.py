import json

from mitmproxy import http

from sdk_logic import respond


SDK_HOSTS = {"jp-sdk-api.yostarplat.com", "jp-sdk-api-bk.yostarplat.com"}
BLOCKED_HOSTS = {"app.adjust.com", "sg-datahub.changzhi.top", "sdk-callback.yo-star.com"}


class SdkMock:
    def request(self, flow: http.HTTPFlow) -> None:
        host = flow.request.pretty_host.lower().rstrip(".")
        if host in BLOCKED_HOSTS or host.endswith(".aliyuncs.com"):
            flow.kill()
            return
        if host not in SDK_HOSTS:
            return
        authorization = flow.request.headers.get("Authorization")
        status_code, payload = respond(
            flow.request.method,
            flow.request.path,
            authorization,
            flow.request.raw_content or b"",
        )
        flow.response = http.Response.make(
            status_code,
            json.dumps(payload, ensure_ascii=False).encode("utf-8"),
            {"Content-Type": "application/json; charset=utf-8"},
        )


addons = [SdkMock()]
