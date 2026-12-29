class SdCard { String a = "/sdcard"; String b = "/sdcard/x"; String c = "file:///sdcard/x"; String d = "x/sdcard"; String e = "/SDCARD"; String f = "/sdcards"; String g = "sdcard/"; String h = "/mnt/sdcard/"; @A("/sdcard") int i; String j = """
  /sdcard/x
  """; String k = """
  foo /sdcard
  """; String l = "\u002fsdcard"; String m = "/sd" + "card"; String n = "/sdc\141rd"; char o = '/'; String p = "/storage/emulated/0"; String q = " /sdcard";
}
