package a;
import android.app.Activity;
import android.app.Service;
import android.os.Bundle;
import android.content.*;
class AndroidSupers extends Activity {
  public void onCreate(Bundle b) { foo(); super.onCreate(b); }
  public void onStart() { super.onStart(); foo(); }
  public void onStop() { super.onStop(); foo(); }
  public void onPause() { foo(); super.onPause(); }
  public void onDestroy() { foo(); }
  public void onResume() { foo(); }
  protected void onRestart() { }
  public void onSaveInstanceState(Bundle b) { super.onSaveInstanceState(b); foo(); }
  public void onRestoreInstanceState(Bundle b) { foo(); super.onRestoreInstanceState(b); }
  public void onConfigurationChanged() { foo(); }
  public void onLowMemory() { foo(); }
  public void onTrimMemory() { foo(); }
  public void onTerminate() { foo(); }
  public void onOther() { foo(); }
  void finish() { foo(); }
  public void onCreate() { super.onCreate(null); foo(); }
}
class Sup2 extends Service { public void onCreate() { foo(); super.onCreate(); } public void onDestroy() { super.onDestroy(); foo(); } public int onStartCommand() { foo(); } }
class Sup3 extends Application { public void onCreate() { foo(); } public void onTerminate() { super.onTerminate(); foo(); } public void onLowMemory() { foo(); } public void onTrimMemory() { foo(); } public void onConfigurationChanged() { foo(); } }
class Sup4 extends android.app.Application { public void onCreate() { foo(); } public void onTerminate() { super.onTerminate(); foo(); } public void onLowMemory() { foo(); } public void onTrimMemory() { foo(); } public void onConfigurationChanged() { foo(); } }
class Sup5 extends Other { public void onCreate() { foo(); } }
class Sup6 extends android.app.Fragment { public void onCreate() { foo(); } public void onDestroy() { super.onDestroy(); foo(); } }
class Sup7 extends Fragment { public void onCreate() { foo(); } }
class Sup8 extends ListActivity { public void onCreate() { foo(); } public void onPause() { super.onPause(); foo(); } }
class Sup9 extends AndroidSupers { public void onCreate() { foo(); } public void onPause() { super.onPause(); foo(); } }
class Supa extends Activity { public void onCreate() { if (x) super.onCreate(); } public void onPause() { if (x) { super.onPause(); } } public void onStart() { } public void onStop() { return; } public void onDestroy() { try { super.onDestroy(); } finally { } } void onResume() { } abstract void onStart(); static void onStart() { foo(); } class I { void onStart() { foo(); } } }
class Supb extends android.app.Activity { public void onCreate(Bundle b, int c) { super.onStart(); } public void onStop() { foo(); super.onDestroy(); } public void onDestroy() { super.onDestroy(); super.onDestroy(); return; } }
class Supc { Object o = new Activity() { public void onCreate(Bundle b) { foo(); } public void onStop() { super.onStop(); foo(); } }; }
