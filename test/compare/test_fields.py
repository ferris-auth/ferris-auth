import unittest
from fields import split


def reply(body, issued=False, clear=False):
    return dict(body=body, status=200, cookieSet=issued, cookieCleared=clear)


class Separation(unittest.TestCase):
    def test_mixed(self):
        a=reply({"user":{"id":1,"phoneNumber":None,"role":"user"},"token":"<redacted>"},True)
        b=reply({"user":{"id":1,"role":"admin"}},True)
        verdict,note=split("core","login",a,b)
        self.assertEqual(verdict,"difference")
        self.assertEqual(note,"policy=body.token config=body.user.phoneNumber other=body.user.role")

    def test_refusal(self):
        live=reply({"user":{"id":1},"session":{"id":2,"userId":1}})
        self.assertEqual(split("leave","empty",live,live)[0],"fail")
        self.assertEqual(split("leave","empty",live,reply(None,clear=True)),
                         ("difference","policy=body other=cookieCleared"))
        self.assertEqual(split("leave","empty",live,{"unsupported":True})[0],"missing")


if __name__=="__main__":
    unittest.main()
