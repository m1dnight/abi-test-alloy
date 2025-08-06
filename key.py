from web3.auto import w3
file = "/Users/christophe/Documents/Code/ethereum/first_contract/keystore/UTC--2025-08-04T13-56-52.023896000Z--4e7939388e65174a59f16a51f60e278012d3efed"
with open(file) as keyfile:
    encrypted_key = keyfile.read()
    private_key = w3.eth.account.decrypt(encrypted_key, 'foobarfoobar')
    print(''.join(format(x, '02x') for x in private_key))