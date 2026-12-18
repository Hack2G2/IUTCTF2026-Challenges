import os, json, time, httpx
from fastapi import FastAPI, Request, HTTPException
from web3 import Web3
from eth_account import Account

ANVIL = "http://anvil:8545"
FLAG = os.environ["FLAG"]
ALLOWED = ("eth_", "net_", "web3_")
DENIED = ("eth_sendTransaction", "eth_sendUnsignedTransaction", "eth_sign")

w3 = Web3(Web3.HTTPProvider(ANVIL))
state = {}

def setup():
    while not w3.is_connected():
        time.sleep(1)
    deployer, player = Account.create(), Account.create()
    for a in (deployer, player):
        w3.provider.make_request("anvil_setBalance", [a.address, hex(100 * 10**18)])
    art = json.load(open("Challenge.json"))
    c = w3.eth.contract(abi=art["abi"], bytecode=art["bytecode"]["object"])
    tx = c.constructor().build_transaction({
        "from": deployer.address,
        "nonce": w3.eth.get_transaction_count(deployer.address),
        "gasPrice": w3.eth.gas_price,
        "value": w3.to_wei(10, "ether"),
    })
    rcpt = w3.eth.wait_for_transaction_receipt(
        w3.eth.send_raw_transaction(deployer.sign_transaction(tx).raw_transaction))
    state.update(
        addr=rcpt.contractAddress, abi=art["abi"],
        player_key=player.key.hex(), player_addr=player.address)

setup()
app = FastAPI()

def ok(call):
    m = call.get("method", "")
    return m.startswith(ALLOWED) and m not in DENIED

@app.post("/rpc")
async def rpc(req: Request):
    body = await req.json()
    calls = body if isinstance(body, list) else [body]
    if not all(ok(c) for c in calls):
        raise HTTPException(403, "method not allowed")
    async with httpx.AsyncClient() as cl:
        r = await cl.post(ANVIL, json=body)
    return r.json()

@app.get("/info")
def info():
    return {"rpc": "/rpc", "chain_id": 31337, "contract": state["addr"],
            "player_address": state["player_addr"], "player_private_key": state["player_key"]}

@app.get("/flag")
def flag():
    c = w3.eth.contract(address=state["addr"], abi=state["abi"])
    if c.functions.isSolved().call():
        return {"flag": FLAG}
    return {"error": "not solved"}