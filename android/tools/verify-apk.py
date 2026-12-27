"""Check release version, package, Android TV support, native libraries and signer."""
import pathlib,zipfile,sys,re,subprocess,hashlib,os
apk=pathlib.Path(sys.argv[1]);version=sys.argv[2];tools=pathlib.Path(sys.argv[3])
assert hashlib.sha256(apk.read_bytes()).hexdigest()==pathlib.Path('dist/latest-android.txt').read_text().split()[1]
out=subprocess.check_output([str(tools/'aapt2'),'dump','badging',str(apk)],text=True)
print(out)
assert "name='com.gamekompanet.rusty'" in out and "versionName='"+version+"'" in out
assert "minSdkVersion:'26'" in out or "sdkVersion:'26'" in out
assert "leanback-launchable-activity:" in out
with zipfile.ZipFile(apk) as z:
    assert z.testzip() is None
    for abi in ('armeabi-v7a','arm64-v8a','x86','x86_64'):
        n=f'lib/{abi}/librusty_android.so';assert n in z.namelist() and z.read(n)[:4]==b'\x7fELF'
    assert 'classes.dex' in z.namelist()
cert=subprocess.check_output([str(tools/'apksigner'),'verify','--verbose','--print-certs',str(apk)],text=True)
print(cert)
assert 'ad4656d86967e9b411145299cd23733384650ef49a38aaa312ddb58908edcbd9' in cert
assert 'Verified using v2 scheme (APK Signature Scheme v2): true' in cert
print('APK package, TV launcher intent, all 4 native ABIs, signature and SHA-256 verified.')
