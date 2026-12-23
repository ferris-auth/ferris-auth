import unittest
from run import classify
from compare import diff, normalized


def response(body=None, status=200):
    return dict(status=status, body=body, cookieSet=False, cookieCleared=False)


class Controls(unittest.TestCase):
    def test_no_false_success(self):
        empty = response()
        for candidate in (None, {"unsupported": True}, response(None,404), response(None,501)):
            self.assertEqual(classify("core","empty",empty,candidate)[0],"missing")
        self.assertEqual(classify("core","login",empty,empty)[0],"fail")
        self.assertEqual(classify("core","logout",empty,empty)[0],"fail")
        self.assertEqual(classify("core","control",{},{} )[0],"missing")
        self.assertEqual(classify("user","gone",empty,empty)[0],"fail")

    def test_error_and_type(self):
        a = response(dict(code="INVALID",message="Denied"),401)
        b = response(dict(code="INVALID",message="Other"),401)
        self.assertEqual(classify("password","reject",a,b)[0],"difference")
        self.assertTrue(diff({"ok": True},{"ok":1}))
        self.assertTrue(diff({"field":None},{}))

    def test_identity(self):
        valid="019c2621-2e67-7f03-a111-000000000001"
        with self.assertRaises(ValueError):
            normalized([response({"user":{"id":valid.replace("7f03","4f03")}})])
        a = normalized([response({"user":{"id":valid},"session":{"userId":valid}})])
        b = normalized([response({"user":{"id":valid},"session":{"userId":valid[:-1]+"2"}})])
        self.assertTrue(diff(a,b))

    def test_revoke(self):
        live=response({"user":{"id":"user"},"session":{"id":"s","userId":"user"}})
        self.assertEqual(classify("ban","empty",live,live)[0],"fail")
        self.assertEqual(classify("ban","empty",live,response())[0],"profile")
        self.assertEqual(classify("revoke","empty",response(),live)[0],"fail")


if __name__ == "__main__":
    unittest.main()
