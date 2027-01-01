const dbfly = require('./dbfly');

async function main() {
  const orders = dbfly.cluster('shop_' + Date.now()).db('sales').table('orders');

  await orders.row(1).addField('price', { Int: 1200 });
  await orders.row(1).addField('note', { Text: 'urgent' });
  await orders.row(1).upField('price', { Int: 1500 });
  console.log('Before migrate:', await orders.row(1).get());

  await orders.migrateField('price', 'price_text', 'text');
  await orders.row(1).delField('note');
  console.log('After migrate & delField:', await orders.row(1).get());
  console.log('Columnar scan:', await orders.scanColumn('price_text'));
}

main().catch(console.error);
