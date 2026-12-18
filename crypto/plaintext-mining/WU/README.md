# Plaintext Mining

> Votre ami vous a envoyé une copie d'un monde Minecraft qu'il rêve de construire avec vous dans 10 ans. 
> Vous connaissant, il a préféré chiffrer l'archive pour éviter que vous ne preniez de l'avance sans lui. 
> Montrez-lui que vous n'avez pas l'intention d'attendre aussi longtemps pour explorer ce monde.


Zip crypto est vulnérable à une attaque par clair connu. Avec 12 octets de plaintext, et leur offset pour équivalent en ciphertext, on peut bruteforce rapidement les possibilités et retrouver la clé de chiffrement.  
Il suffit de retrouver alors 12 octets de ciphertext que l'on connait en plaintext. On remarque ```plugins/MythicMobs/generation/resource_pack.zip```, c'est un ressource pack, il contient donc forcément pack.mcmeta, très probablement en première position de l'en-tete local du zip. Pour trouver l'offset, on regarde :  
https://en.wikipedia.org/wiki/ZIP_(file_format)#File_headers  
On connait les 4 premiers octets mais pas la suite, on ne peut pas utiliser ça.  
On voit qu'à l'offset 26, on trouve la longueur du nom du fichier (2 octets), puis à 28, deux octets de données supplémentaires (ici à 0), puis enfin le nom du fichier.  
On peut donc accumuler 2+2+len("pack.mcmeta") = 15 octets. Parfait !. Notre plaintext ressemblerai donc à ceci (hex) : ```0b00 0000 7061 636b 2e6d 636d 6574 61```  
On utilise bkcrack à l'offset 26 de ```plugins/MythicMobs/generation/resource_pack.zip``` avec ```bkcrack -C ZipCryptoIsWeak.zip -c "plugins/MythicMobs/generation/resource_pack.zip" -p plain.bin -o 26```  
On trouve les clés, on déchiffre l'archive et on récupère le flag : ```bkcrack -C ZipCryptoIsWeak.zip -k de9be543 10fc4f77 18ec8f01 -D decrypted.zip```  

