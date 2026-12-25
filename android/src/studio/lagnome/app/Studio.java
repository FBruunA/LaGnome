package studio.lagnome.app;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.*;
import android.content.res.Configuration;
import android.database.Cursor;
import android.graphics.Color;
import android.graphics.Insets;
import android.hardware.usb.UsbManager;
import android.net.Uri;
import android.os.*;
import android.provider.MediaStore;
import android.provider.OpenableColumns;
import android.view.View;
import android.view.WindowInsets;
import android.webkit.*;
import android.window.OnBackInvokedDispatcher;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.LinkedHashSet;
import java.util.Locale;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicLong;

/** Android owns picker grants, media streams, drive selection and app lifecycle.
 * Only the trusted, packaged editor gets a message port. */
public final class Studio extends Activity {
    private static final String ORIGIN = "https://studio.lagnome.invalid";
    private static final int PHOTO = 20, OPEN = 21, LINK = 22, CREATE = 23, IMPORT = 24;
    private static final int LIMIT = 96 * 1024 * 1024;
    private static final ExecutorService JOBS = Executors.newSingleThreadExecutor(
        action -> new Thread(null, action, "LaGnome digitizer", 12L * 1024 * 1024));
    private final Handler main = new Handler(Looper.getMainLooper());
    private final AtomicLong last = new AtomicLong();
    private final AtomicLong lastInspection = new AtomicLong();
    private WebView web;
    private WebMessagePort port;
    private DriveStore drives;
    private boolean ready, pending, dirty, recovered;
    private volatile boolean closed;
    private String linking;
    private volatile String lastSlice;
    private File draft;
    private Staged output;
    private static final class Staged {
        final File file;
        final String type, name, ext;
        Staged(File file, String type, String name, String ext) {
            this.file = file; this.type = type; this.name = name; this.ext = ext;
        }
    }

    private static JSONObject json(Object... fields) {
        JSONObject o = new JSONObject();
        try { for(int i=0;i<fields.length;i+=2) o.put((String) fields[i],fields[i+1]); }
        catch(JSONException invalid) { throw new IllegalArgumentException(invalid); }
        return o;
    }
    private static String text(InputStream input) throws IOException {
        try(InputStream in=input; ByteArrayOutputStream out=new ByteArrayOutputStream()){
            copy(in,out); return out.toString("UTF-8");
        }
    }
    private static void copy(InputStream in, OutputStream out) throws IOException {
        if (in==null || out==null) throw new IOException("Storage is unavailable. Reconnect it or choose another folder.");
        byte[] buffer=new byte[32768];
        int total=0;
        for(int count;(count=in.read(buffer))!=-1;){
            total+=count;
            if(total>LIMIT) throw new IOException("Choose a picture or project up to 96 MB.");
            out.write(buffer,0,count);
        }
        if(total==0) throw new IOException("This file is empty. Choose another file.");
    }
    private void emit(String value){
        main.post(()->{ if (!closed && port!=null) port.postMessage(new WebMessage(value)); });
    }
    private void notifyEditor(Object... fields){ emit(json(fields).toString()); }
    private void busy(String message){ pending=true; notifyEditor("type","busy","message", message); }
    private void end(String reply){
        main.post(()->{
            pending=false;
            emit(reply);
        });
    }
    private void cancel(){ end("{\"type\":\"cancel\"}"); }
    private void error(String msg){end(json("type","error","message",msg).toString());}
    interface Job { void run() throws Exception; }
    private void work(Job job) {
        JOBS.execute(()->{
            if(closed)return;
            try { job.run(); }
            catch(Exception | OutOfMemoryError | LinkageError problem){
                String msg=problem instanceof IOException ? problem.getMessage() : null;
                error(msg!=null?msg:"Couldn’t finish. Try a smaller picture or a different storage location.");
            }
        });
    }
    private static String rust(String raw, String path) throws IOException {
        String result=Engine.run(raw,path);
        if(result==null) throw new IOException("The design could not be processed. Try a smaller image.");
        return result;
    }

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        drives=new DriveStore(this);
        draft=new File(getFilesDir(),"Recovered.loom");
        web=new WebView(this);
        web.setBackgroundColor(Color.rgb(250,248,241));
        web.setOverScrollMode(View.OVER_SCROLL_NEVER);
        WebSettings settings=web.getSettings();
        settings.setAllowFileAccess(false); settings.setAllowContentAccess(false);
        settings.setBlockNetworkLoads(true); settings.setJavaScriptEnabled(true);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        settings.setJavaScriptCanOpenWindowsAutomatically(false);
        settings.setSupportZoom(false);
        settings.setTextZoom(100);
        web.setWebViewClient(new WebViewClient(){
            @Override public boolean shouldOverrideUrlLoading(WebView w,WebResourceRequest request){return true;}
            @Override public WebResourceResponse shouldInterceptRequest(WebView w,WebResourceRequest request){
                return new WebResourceResponse("text/plain","utf-8",new ByteArrayInputStream(new byte[0]));
            }
            @Override public void onPageFinished(WebView w,String url){
                if(port!=null || closed || !(ORIGIN+"/").equals(url))return;
                WebMessagePort[] pair=w.createWebMessageChannel();
                port=pair[0];
                port.setWebMessageCallback(new WebMessagePort.WebMessageCallback(){
                    @Override public void onMessage(WebMessagePort channel, WebMessage message) {
                        if(!closed)request(message.getData());
                    }
                });
                w.postWebMessage(new WebMessage("LaGnome",new WebMessagePort[]{pair[1]}),Uri.parse(ORIGIN));
            }
        });
        // A parent container consumes cutouts and keyboard insets on edge-to-edge displays.
        android.widget.FrameLayout frame=new android.widget.FrameLayout(this);
        frame.setBackgroundColor(Color.rgb(250,248,241));
        frame.addView(web);
        if (Build.VERSION.SDK_INT>=30){
            getWindow().setDecorFitsSystemWindows(false);
            frame.setOnApplyWindowInsetsListener((view,insets)->{
                Insets pad=insets.getInsets(WindowInsets.Type.systemBars()|WindowInsets.Type.displayCutout()|WindowInsets.Type.ime());
                view.setPadding(pad.left,pad.top,pad.right,pad.bottom);
                return WindowInsets.CONSUMED;
            });
        }
        setContentView(frame);
        if(Build.VERSION.SDK_INT>=33) getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
            OnBackInvokedDispatcher.PRIORITY_DEFAULT,this::back);
        IntentFilter media=new IntentFilter();
        for(String event:new String[]{Intent.ACTION_MEDIA_MOUNTED,Intent.ACTION_MEDIA_UNMOUNTED,Intent.ACTION_MEDIA_EJECT,Intent.ACTION_MEDIA_REMOVED,Intent.ACTION_MEDIA_BAD_REMOVAL})
            media.addAction(event);
        media.addDataScheme("file");
        IntentFilter hardware=new IntentFilter(UsbManager.ACTION_USB_DEVICE_ATTACHED);
        hardware.addAction(UsbManager.ACTION_USB_DEVICE_DETACHED);
        for(IntentFilter filter:new IntentFilter[]{media,hardware}){
            if(Build.VERSION.SDK_INT>=33) registerReceiver(watcher,filter,Context.RECEIVER_EXPORTED);
            else registerReceiver(watcher,filter);
        }
        try {
            web.loadDataWithBaseURL(ORIGIN+"/",text(getAssets().open("studio.html")),"text/html","UTF-8",null);
        } catch(IOException e){ fatal(); }
        main.postDelayed(()->{if(!ready && !closed)fatal();},15000);
    }
    private void fatal(){
        if(isFinishing() || closed) return;
        new AlertDialog.Builder(this).setTitle("LaGnome couldn’t start")
            .setMessage("Check that Android System WebView is up to date, then reopen LaGnome.")
            .setPositiveButton("Close",(d,b)->finish()).show();
    }
    @Override public void onBackPressed(){back();}
    private void back(){
        if(!ready){finish();return;}
        if(!pending)notifyEditor("type","back");
    }
    private void confirm(Runnable next){
        confirm(next,()->{});
    }
    private void confirm(Runnable next,Runnable declined){
        if(!dirty){next.run();return;}
        new AlertDialog.Builder(this).setTitle("Discard your edits?")
            .setMessage("Keep editing to save a .loom project before leaving this design.")
            .setNegativeButton("Keep editing",(d,b)->declined.run())
            .setOnCancelListener(d->declined.run())
            .setPositiveButton("Discard",(d,b)->next.run()).show();
    }
    private final Runnable scanLater=()->scan();
    private final BroadcastReceiver watcher=new BroadcastReceiver(){
        @Override public void onReceive(Context context,Intent intent) {
            // The broadcast is only a wake-up hint. Query StorageManager again.
            main.removeCallbacks(scanLater);scan();
            main.postDelayed(scanLater,1400);
        }
    };
    private void scan() {
        if(!ready || closed)return;
        JOBS.execute(()->{
            JSONArray items=new JSONArray();
            for(DriveStore.Drive d:drives.drives()) items.put(json("id",d.id,"label",d.label,
                "linked",d.linked,"writable",d.writable,"bytes",d.totalBytes));
            notifyEditor("type","drives","items",items,"usb",drives.usbAttached());
        });
    }
    @Override protected void onResume(){super.onResume(); if(web!=null)web.onResume();scan();}
    @Override protected void onPause(){if(web!=null)web.onPause();super.onPause();}
    @Override protected void onStop(){
        super.onStop();
        String request=lastSlice;
        if(!dirty || request==null || isFinishing())return;
        JOBS.execute(()->{
            try {
                JSONObject snapshot=new JSONObject(request).put("type","snapshot");
                rust(snapshot.toString(),draft.getAbsolutePath());
            } catch(Exception ignored) { /* Lifecycle recovery is best effort. */ }
        });
    }
    @Override protected void onDestroy(){
        closed=true; main.removeCallbacksAndMessages(null); unregisterReceiver(watcher);
        abandon();
        if(port!=null) port.close();
        web.destroy();
        JOBS.execute(()->Engine.run("{\"type\":\"close\"}",""));
        super.onDestroy();
    }
    private void request(String raw){
        if(raw==null || raw.length()>16*1024*1024){error("This design has too many settings.");return;}
        JSONObject msg;
        try {msg=new JSONObject(raw);}catch(JSONException bad){error("Try opening this design again.");return;}
        String cmd=msg.optString("type"), drive=msg.optString("drive");
        if("dirty".equals(cmd)){
            dirty=msg.optBoolean("value") || recovered;
            if(!dirty)JOBS.execute(()->draft.delete());
            return;
        }
        if("scan".equals(cmd)){scan();return;}
        if("catalogueClosed".equals(cmd)){
            web.setLayerType(View.LAYER_TYPE_NONE,null);
            return;
        }
        if("catalogue".equals(cmd) && "thumbs".equals(msg.optString("action"))){
            // Thumbnails do not own the busy overlay or the pending file operation.
            long revision=msg.optLong("revision");
            JOBS.execute(()->{
                if(closed)return;
                try {
                    String reply=rust(raw,"");
                    if(reply.contains("\"type\":\"catalogueThumbs\"")){emit(reply);return;}
                } catch(Exception | OutOfMemoryError | LinkageError ignored) {}
                notifyEditor("type","catalogueThumbs","revision",revision,"images",new JSONObject());
            });
            return;
        }
        if("slice".equals(cmd) || "inspect".equals(cmd)){
            // Candidate traces must not replace the recoverable editor settings.
            final boolean inspect="inspect".equals(cmd);
            final AtomicLong revision=inspect ? lastInspection : last;
            final long n=revision.incrementAndGet();
            if(!inspect)lastSlice=raw;
            JOBS.execute(()->{
                if(n!=revision.get() || closed)return;
                String response;
                try {response=rust(raw,"");}
                catch(Exception|OutOfMemoryError ex){
                    response=json("type","error","id",msg.optLong("id"),"message","Try a smaller design or fewer colors.").toString();
                }
                if(n==revision.get())emit(response);
            });
            return;
        }
        if(pending)return;
        switch(cmd){
            case "ready":
                if(ready)return;
                ready=true;busy("Preparing your hoop…");
                work(()->{
                    emit(rust(raw,new File(getFilesDir(),"Catalogue").getAbsolutePath()));
                    if(draft.isFile()){
                        String saved=rust("{\"type\":\"open\"}",draft.getAbsolutePath());
                        if(saved.contains("\"type\":\"image\"")){opened(saved,true);return;}
                    }
                    garden();
                });
                scan();break;
            case "catalogue":
                // Keep the static grid on a single bitmap while WebView replaces thumbnails.
                // Some Android renderers reuse stale tiles across keyboard and dialog resizes.
                if("list".equals(msg.optString("action")))web.setLayerType(View.LAYER_TYPE_SOFTWARE,null);
                switch(msg.optString("action")){
                    case "open":
                        pending=true;
                        confirm(()->{
                            busy("Opening project…");
                            work(()->opened(rust(raw,""),false));
                        },this::cancel);
                        break;
                    case "import":
                        pending=true;
                        try {
                            startActivityForResult(document(false)
                                .putExtra(Intent.EXTRA_ALLOW_MULTIPLE,true),IMPORT);
                        } catch(RuntimeException missing){
                            error("Android Files could not open. Check that the Files app is enabled.");
                        }
                        break;
                    default:
                        busy("Updating catalogue…");
                        work(()->end(rust(raw,"")));
                }
                break;
            case "open":case "gallery":
                confirm(()->pick("gallery".equals(cmd)));break;
            case "garden":case "demo":case "sampler":case "mascot":
                confirm(()->{busy("Opening sample…");work(()->{
                    if(cmd.equals("garden"))garden(); else opened(rust(raw,""),false);
                });});break;
            case "save":case "export":case "svg":
                busy(cmd.equals("export")?"Checking stitches…":"Preparing file…");
                work(()->stage(raw,cmd,drive,msg.optString("name")));break;
            case "link":
                try{ linking=drive;pending=true;startActivityForResult(drives.picker(drive),LINK); }
                catch(Exception ex){error("Reconnect your drive and choose the folder again.");scan();}
                break;
            case "forget":
                work(()->{drives.forget(drive);scan();});break;
            case "reference":
                int index=msg.optInt("index",-1);
                try {
                    String[] urls=text(getAssets().open("references.txt")).split("\n");
                    if(index>=0 && index<urls.length && urls[index].startsWith("https://www.janome.com/"))
                        startActivity(new Intent(Intent.ACTION_VIEW,Uri.parse(urls[index])));
                }catch(Exception e){android.widget.Toast.makeText(this,"No browser available",android.widget.Toast.LENGTH_LONG).show();}
                break;
            case "close":
                confirm(()->{dirty=false;JOBS.execute(()->draft.delete());finish();});break;
        }
    }

    private void opened(String reply,boolean restore) {
        boolean ok=reply.contains("\"type\":\"image\"");
        if(ok && !restore)draft.delete();
        main.post(()->{
            if(ok){dirty=recovered=restore;lastSlice=null;}
            pending=false;
            emit(reply);
            if(restore)notifyEditor("type","recovered");
        });
    }
    private void garden() throws Exception {
        File tmp=new File(getCacheDir(),"Blue Garden.loom");
        try{
            try(InputStream in=getAssets().open("Blue-Garden.loom");OutputStream out=new FileOutputStream(tmp)){
                copy(in,out);
            }
            String image=rust("{\"type\":\"open\"}",tmp.getAbsolutePath());
            opened(image.replace("\"demo\":false","\"demo\":true"),false);
        }finally{tmp.delete();}
    }
    private Intent document(boolean photos){
        return new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
            .setType(photos?"image/*":"*/*").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
    }
    private void pick(boolean photos){
        pending=true;
        try{
            if(photos){
                try { startActivityForResult(new Intent(MediaStore.ACTION_PICK_IMAGES).setType("image/*"),PHOTO);return; }
                catch(ActivityNotFoundException | SecurityException unavailable){ /* Use Android Files below. */ }
            }
            startActivityForResult(document(photos),photos?PHOTO:OPEN);
        }catch(Exception e){error("Android Files could not open. Check that the Files app is enabled.");}
    }
    private static String safeName(String label) {
        String name=label==null?"":label.replaceAll("[/\\\\\\p{Cntrl}]","_").trim();
        if(name.codePointCount(0,name.length())>100)
            name=name.substring(name.offsetByCodePoints(name.length(),-100));
        while(name.getBytes(StandardCharsets.UTF_8).length>210)name=name.substring(name.offsetByCodePoints(0,1));
        if(name.startsWith("."))name="_"+name;
        return name.isEmpty()?"Picture.png":name;
    }
    private String filename(Uri uri,String fallback) {
        try(Cursor c=getContentResolver().query(uri,new String[]{OpenableColumns.DISPLAY_NAME},null,null,null)){
            if(c!=null && c.moveToFirst() && !c.isNull(0))return safeName(c.getString(0));
        }catch(RuntimeException ignored){}
        return fallback;
    }
    private void openFile(Uri uri) throws Exception {
        File dir=Files.createTempDirectory(getCacheDir().toPath(),"picture").toFile();
        File file=new File(dir,filename(uri,"Picture.png"));
        try{
            try(InputStream input=getContentResolver().openInputStream(uri);OutputStream out=new FileOutputStream(file)){
                copy(input,out);
            }
            opened(rust("{\"type\":\"open\"}",file.getAbsolutePath()),false);
        }finally{file.delete();dir.delete();}
    }
    private void importProjects(Intent data) throws Exception {
        LinkedHashSet<Uri> selected=new LinkedHashSet<>();
        if(data.getData()!=null)selected.add(data.getData());
        ClipData clip=data.getClipData();
        if(clip!=null)for(int i=0;i<clip.getItemCount();i++)selected.add(clip.getItemAt(i).getUri());
        if(selected.isEmpty()){cancel();return;}
        File batch=Files.createTempDirectory(getFilesDir().toPath(),"catalogue-import-").toFile();
        ArrayList<File> copies=new ArrayList<>();
        int skipped=0;
        try {
            for(Uri uri:selected){
                if(closed)return;
                if(uri==null || !"content".equals(uri.getScheme())){skipped++;continue;}
                // Preserve duplicate display names from separate storage providers.
                File dir=new File(batch,String.format(Locale.ROOT,"%010d",copies.size()));
                File file=new File(dir,filename(uri,"Project.loom"));
                if(!dir.equals(file.getParentFile())){skipped++;continue;}
                copies.add(file);
                try {
                    if(!dir.mkdir())throw new IOException();
                    try(InputStream in=getContentResolver().openInputStream(uri);
                        OutputStream out=Files.newOutputStream(file.toPath(),java.nio.file.StandardOpenOption.CREATE_NEW)){
                        copy(in,out);
                    }
                } catch(IOException | RuntimeException unreadable){
                    // A partially read file must never be treated as a valid project.
                    if(file.exists() && !file.delete())throw new IOException("Couldn’t prepare this batch. Try again.");
                    skipped++;
                }
            }
            if(skipped==selected.size())throw new IOException("Choose readable .loom projects up to 96 MB each.");
            String reply=rust("{\"type\":\"catalogue\",\"action\":\"import\"}",batch.getAbsolutePath());
            if(skipped>0){
                JSONObject result=new JSONObject(reply);
                String summary=result.optString("message","")+" Skipped "+skipped+" unreadable "
                    +(skipped==1?"file.":"files.");
                reply=result.put("message",summary.trim()).toString();
            }
            end(reply);
        } finally {
            for(File file:copies){file.delete();file.getParentFile().delete();}
            batch.delete();
        }
    }
    // Both SAF and USB require a byte-for-byte read-back before storing a
    // catalogue copy. Failure of the secondary copy must not undo the receipt.
    private String verified(String type,String name,String drive) {
        boolean save="save".equals(type);
        JSONObject receipt=json("type","success","message","Saved and verified · "+name);
        if(save || "export".equals(type)){
            try{
                JSONObject result=new JSONObject(rust(save?"{\"type\":\"savedAs\"}":"{\"type\":\"exported\"}",name));
                if(!"success".equals(result.optString("type")))throw new IOException();
                receipt=result;
            }catch(Exception | OutOfMemoryError | LinkageError failed){
                receipt=json("type","success","message","Saved and verified · "+name,
                    "saved",save,"project",save?name:null,
                    "catalogueWarning","The catalogue copy could not be confirmed.");
            }
        }
        if(drive!=null)return json("type","transferred","name",name,"drive",drive,
            "catalogueWarning",receipt.opt("catalogueWarning")).toString();
        return receipt.toString();
    }

    private static void releaseStage(File file){
        file.delete();
        Engine.run("{\"type\":\"cancel\"}","");
    }
    private void stage(String request,String type,String drive,String custom) throws Exception {
        String ext=type.equals("export")?".JEF":type.equals("svg")?".svg":".loom";
        File file=new File(getCacheDir(),"outgoing"+ext);
        boolean picker=false;
        try {
            JSONObject result=new JSONObject(rust(request,file.getAbsolutePath()));
            if(!result.optBoolean("staged")){end(result.toString());return;}
            String label=safeName(result.getString("suggested"));
            if(type.equals("export")&&!custom.isEmpty())label=DriveStore.filename(custom);
            Staged staged=new Staged(file,type,label,ext);
            if(type.equals("export") && !drive.isEmpty()){
                try {
                    notifyEditor("type","busy","message","Writing and verifying "+label+"…");
                    String finalName=drives.transfer(drive,label,Files.readAllBytes(file.toPath()));
                    end(verified(type,finalName,drive));
                }finally{scan();}
                return;
            }
            picker=main.post(()->{
                if(closed){JOBS.execute(()->releaseStage(file));return;}
                output=staged;
                try {startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT)
                    .addCategory(Intent.CATEGORY_OPENABLE).setType(type.equals("svg")?"image/svg+xml":"application/octet-stream")
                    .putExtra(Intent.EXTRA_TITLE,staged.name),CREATE);}
                catch(RuntimeException e){abandon();error("Android Files is unavailable.");}
            });
        } finally {
            if(!picker)releaseStage(file);
        }
    }
    private void abandon(){
        Staged staged=output;output=null;
        if(staged!=null)JOBS.execute(()->releaseStage(staged.file));
    }
    private void store(Uri uri,Staged staged) throws Exception {
        try {
            String name=filename(uri,staged.name);
            if(!name.toLowerCase(Locale.ROOT).endsWith(staged.ext.toLowerCase(Locale.ROOT)))
                throw new IOException("Keep the "+staged.ext+" extension when saving this file.");
            try(InputStream in=new FileInputStream(staged.file);OutputStream out=getContentResolver().openOutputStream(uri,"wt")){
                copy(in,out);
            }
            try(InputStream check=getContentResolver().openInputStream(uri);InputStream file=new FileInputStream(staged.file)){
                if(check==null)throw new IOException("Couldn’t verify the file. Check the destination.");
                BufferedInputStream a=new BufferedInputStream(check),b=new BufferedInputStream(file);
                int x;
                do{x=b.read();if(a.read()!=x)throw new IOException("File verification failed. Check free space and save again.");}while(x!=-1);
            }
            String receipt=verified(staged.type,name,null);
            if("save".equals(staged.type))main.post(()->{recovered=false;end(receipt);});
            else end(receipt);
        } finally {releaseStage(staged.file);}
    }
    @Override protected void onActivityResult(int code,int result,Intent data){
        super.onActivityResult(code,result,data);
        if(code==IMPORT){
            // A multi-selection usually arrives in ClipData with no data URI.
            if(result!=RESULT_OK || data==null){cancel();return;}
            busy("Importing projects…");
            work(()->importProjects(data));
            return;
        }
        Uri uri=data==null?null:data.getData();
        if(result!=RESULT_OK || uri==null || !"content".equals(uri.getScheme())){
            if(code==CREATE)abandon();
            cancel();return;
        }
        if(code==LINK){
            String id=linking;
            if(id==null){error("Choose the drive again.");return;}
            work(()->{drives.link(id,uri,data.getFlags());scan();end(json("type","linked","drive",id).toString());});
        }else if(code==CREATE){
            Staged staged=output;output=null;
            if(staged==null){error("Please save again. Android restarted LaGnome.");return;}
            busy("Saving and verifying…");work(()->store(uri,staged));
        }else if(code==PHOTO || code==OPEN){
            busy("Tracing artwork…");work(()->openFile(uri));
        }
    }
}
