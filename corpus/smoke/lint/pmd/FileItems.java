package a;
import org.apache.commons.fileupload.FileItem;
import org.apache.commons.fileupload.disk.DiskFileItem;
class FileItems { FileItem f; DiskFileItem d; org.apache.commons.fileupload2.core.FileItem f2; Other o;
  void m(FileItem p, FileItem... ps) { p.get(); p.getString(); p.getString("UTF-8"); p.getInputStream(); f.get(); this.f.get(); d.get(); f2.get(); o.get(); ps[0].get(); for (FileItem q : ps) q.get(); foo().get(); var v = p; v.get(); ((FileItem) o.x).get(); Runnable r = p::get; bar().getString(); p.get(1); new DiskFileItem().get(); }
  FileItem bar() { return null; }
  void n(java.util.List<FileItem> l) { l.get(0).get(); l.forEach(x -> x.get()); for (var q : l) q.get(); }
}
