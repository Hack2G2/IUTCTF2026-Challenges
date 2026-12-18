On arrive sur le dump avec aucune information sur l'attaque. On regarde la liste les processus avec psscan et psstree.

On remarque l'executable MyPictures.exe qui semble être suspect : 
```bash
***     | 3568 | 3552 |   explorer.exe | 0xe382e0a3f080 |      80 |       - |         1 | False | 2026-09-30 12:03:21.000000 UTC |                            N/A |                                                                                                        \Device\HarddiskVolume2\Windows\explorer.exe |                                                                                                                                                                                                                                                                                                                               C:\Windows\Explorer.EXE |                                                                                                        C:\Windows\Explorer.EXE
****    | 4964 | 3568 |     msedge.exe | 0xe382e00eb080 |       0 |       - |         1 | False | 2026-09-30 12:11:00.000000 UTC | 2026-09-30 12:21:46.000000 UTC |                                                                   \Device\HarddiskVolume2\Program Files (x86)\Microsoft\Edge\Application\msedge.exe |                                                                                                                                                                                                                                                                                                                                                     - |                                                                                                                              -
*****   | 5332 | 4964 |     msedge.exe | 0xe382e1053080 |       0 |       - |         1 | False | 2026-09-30 12:11:02.000000 UTC | 2026-09-30 12:21:34.000000 UTC |                                                                   \Device\HarddiskVolume2\Program Files (x86)\Microsoft\Edge\Application\msedge.exe |                                                                                                                                                                                                                                                                                                                                                     - |                                                                                                                              -
****    |  908 | 3568 |   VBoxTray.exe | 0xe382db6e2080 |      12 |       - |         1 | False | 2026-09-30 12:03:42.000000 UTC |                            N/A |                                                                                               \Device\HarddiskVolume2\Windows\System32\VBoxTray.exe |                                                                                                                                                                                                                                                                                                                   "C:\Windows\System32\VBoxTray.exe"  |                                                                                               C:\Windows\System32\VBoxTray.exe
****    | 5116 | 3568 |        cmd.exe | 0xe382e0740080 |       2 |       - |         1 | False | 2026-09-30 12:10:11.000000 UTC |                            N/A |                                                                                                    \Device\HarddiskVolume2\Windows\System32\cmd.exe |                                                                                                                                                                                                                                                                                                                        "C:\Windows\system32\cmd.exe"  |                                                                                                    C:\Windows\system32\cmd.exe
*****   | 1104 | 5116 |    conhost.exe | 0xe382e1c84340 |       4 |       - |         1 | False | 2026-09-30 12:10:11.000000 UTC |                            N/A |                                                                                                \Device\HarddiskVolume2\Windows\System32\conhost.exe |                                                                                                                                                                                                                                                                                                               \??\C:\Windows\system32\conhost.exe 0x4 |                                                                                                C:\Windows\system32\conhost.exe
*****   | 1516 | 5116 | MyPictures.exe | 0xe382de4de080 |       0 |       - |         1 | False | 2026-09-30 12:23:55.000000 UTC | 2026-09-30 12:23:55.000000 UTC |                                                                                          \Device\HarddiskVolume2\Users\DUCK\Pictures\MyPictures.exe |                                                                                                                                                                                                                                                                                                                                                     - |                                                                                                                              -
```

Après des essais de dump infructueux sur MyPictures.exe, on veut savoir pourquoi il a été lancé par cmd.exe.

On dump alors le processus cmd.exe avec le pid 5116 (parent de MyPictures.exe)

```bash
vol3 -f win10_chall.raw windows.memmap --pid 5116 --dump 
```
Avec
```bash
strings -a -e l pid.5116.dmp | grep -i -C 5 "MyPictures"
```
On remarque rapidement que MyPictures a bien été lancé depuis le cmd avec l'argument 3568.

(On peut aussi voir le DLL à cet endroit)

On va alors voir le processus avec le pid 3568.
ON remarque que parmi les dll chargées, il y a injected-dll.dll
```bash 
vol3 -f win10_chall.raw windows.dlllist --pid 3568
...
3568	explorer.exe	0x7ffc7a870000	0x15000	injected-dll.dll	C:\Users\Public\Documents\injected-dll.dll	6	2026-09-30 12:23:55.000000 UTC	Disabled
```
On peut alors effectuer un filescan ou un vadinfo pour localiser l'adresse de la DLL. 
On utilise un filescan ou VADinfo avec un grep sur le nom de la DLL.

VERSION VAD
```bash
vol3 -f win10_chall.raw windows.vadinfo --pid 3568 --address 0x7ffc7a870000 --dump
Volatility 3 Framework 2.28.1
Progress:  100.00		PDB scanning finished                        
PID	Process	Offset	Start VPN	End VPN	Tag	Protection	CommitCharge	PrivateMemory	Parent	File	File output

3568	explorer.exe	0xffffe382e3255b40	0x7ffc7a870000	0x7ffc7a884fff	Vad 	PAGE_EXECUTE_WRITECOPY	5	0	0xffffe382e15940c0	\Users\Public\Documents\injected-dll.dll	pid.3568.vad.0x7ffc7a870000-0x7ffc7a884fff.dmp
```

VERSION FILESCAN
```bash
vol3 -f win10_chall.raw windows.dumpfile --virtaddr 0xe382e2ed9230
```

```bash
file file.0xe382e2ed9230.0xe382e1bb84f0.ImageSectionObject.injected-dll.dll.img 
file.0xe382e2ed9230.0xe382e1bb84f0.ImageSectionObject.injected-dll.dll.img: PE32+ executable (DLL) (console) x86-64, for MS Windows, 18 sections
```

On voit du code lisible dans la dll dont les commandes run et un code base 64 : `RjFyNXRfMHJfUzNjT25kXzFuamVjVDFvbiE=`
![alt text](image.png)

On a alors le flag :  IUTCTF{F1r5t_0r_S3cOnd_1njecT1on!}
